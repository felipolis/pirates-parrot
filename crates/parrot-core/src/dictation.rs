//! A dictation: the microphone wired to a recognition on background threads,
//! reporting the live transcript and the voice level as it goes.
//!
//! Two threads share the work. The listener measures the loudness and never
//! waits, so the level stays smooth; the recognizer transcribes whatever piled
//! up since its last pass, however long that took.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crate::audio::{AudioCapture, CaptureMessage};
use crate::error::{Error, Result};
use crate::language::Language;
use crate::transcriber::{Interrupter, Recognition, Transcriber};
use crate::transcript::LiveTranscript;

/// Something that happened during a dictation.
#[derive(Debug, Clone, PartialEq)]
pub enum DictationEvent {
    /// The transcript changed. Carries the whole text so far.
    Transcript(LiveTranscript),
    /// Microphone loudness in `0.0..=1.0`, sent a few dozen times per second.
    Level(f32),
    /// The microphone stopped delivering audio. The dictation should be
    /// finished to keep what was transcribed so far.
    DeviceLost(String),
}

/// How a dictation should listen.
#[derive(Debug, Clone, Default)]
pub struct DictationOptions {
    /// The language spoken, or automatic detection.
    pub language: Language,
    /// Identifier from [`crate::list_input_devices`], or `None` for the
    /// system default microphone.
    pub input_device: Option<String>,
}

/// A live dictation: the microphone is recording and audio is transcribed
/// on a background thread as it arrives.
///
/// End it with [`Dictation::finish`] to get the text, or [`Dictation::cancel`]
/// to throw it away. Dropping it cancels.
#[derive(Debug)]
pub struct Dictation {
    capture: Option<AudioCapture>,
    recognizer: Option<JoinHandle<Result<String>>>,
    interrupter: Interrupter,
    cancelled: Arc<AtomicBool>,
    /// Shows whoever wants to unload the model that it is in use.
    _transcriber: Arc<Transcriber>,
}

impl Dictation {
    /// Starts recording and transcribing. `on_event` is called from background
    /// threads.
    pub fn start(
        transcriber: &Arc<Transcriber>,
        options: &DictationOptions,
        on_event: impl Fn(DictationEvent) + Send + Sync + 'static,
    ) -> Result<Self> {
        let (capture_tx, capture_rx) = mpsc::channel();
        // Audio recorded before the threads start waits in the channel.
        let capture = AudioCapture::start(options.input_device.as_deref(), capture_tx)?;
        let recognition = transcriber.start_recognition(options.language, capture.sample_rate())?;
        let interrupter = recognition.interrupter();
        let cancelled = Arc::new(AtomicBool::new(false));
        let on_event = Arc::new(on_event);

        let (speech_tx, speech_rx) = mpsc::channel();
        // It ends by itself once the capture stops, so nobody waits for it.
        thread::Builder::new()
            .name("dictation-listener".to_owned())
            .spawn({
                let on_event = Arc::clone(&on_event);
                move || listen(&capture_rx, &speech_tx, &*on_event)
            })?;
        let recognizer = thread::Builder::new()
            .name("dictation-recognizer".to_owned())
            .spawn({
                let cancelled = Arc::clone(&cancelled);
                move || recognize(recognition, &speech_rx, &cancelled, &*on_event)
            })?;

        Ok(Self {
            capture: Some(capture),
            recognizer: Some(recognizer),
            interrupter,
            cancelled,
            _transcriber: Arc::clone(transcriber),
        })
    }

    /// Stops the microphone and waits for the final transcript.
    pub fn finish(mut self) -> Result<String> {
        self.stop_listening();
        self.recognizer
            .take()
            .expect("the recognizer is only taken when the dictation ends")
            .join()
            .map_err(|_| Error::WorkerPanicked)?
    }

    /// Stops the microphone and discards the transcript.
    pub fn cancel(self) {
        // Dropping performs the cancellation.
    }

    /// Stops the microphone, and the pass under way: whatever comes next, its
    /// result is already out of date.
    fn stop_listening(&mut self) {
        self.capture.take();
        self.interrupter.interrupt();
    }
}

impl Drop for Dictation {
    fn drop(&mut self) {
        let Some(recognizer) = self.recognizer.take() else {
            return;
        };
        self.cancelled.store(true, Ordering::Relaxed);
        self.stop_listening();
        // A cancelled dictation has no result to report; problems are still
        // logged.
        match recognizer.join() {
            Ok(Ok(_)) => {}
            Ok(Err(error)) => log::warn!("the cancelled dictation had failed: {error}"),
            Err(_) => log::error!("the dictation recognizer panicked"),
        }
    }
}

/// Listener loop: reports the voice level and passes the audio on until the
/// capture stops.
fn listen(
    capture: &Receiver<CaptureMessage>,
    recognizer: &Sender<Vec<f32>>,
    on_event: &impl Fn(DictationEvent),
) {
    let mut meter = LevelMeter::default();
    for message in capture {
        match message {
            CaptureMessage::Audio(samples) => {
                if let Some(level) = meter.measure(&samples) {
                    on_event(DictationEvent::Level(level));
                }
                if recognizer.send(samples).is_err() {
                    // The recognizer failed; finishing the dictation says why.
                    return;
                }
            }
            CaptureMessage::Failed(reason) => {
                on_event(DictationEvent::DeviceLost(reason));
                return;
            }
        }
    }
}

/// Recognizer loop: transcribes the audio as it arrives, then returns the
/// final transcript.
fn recognize(
    mut recognition: Recognition,
    audio: &Receiver<Vec<f32>>,
    cancelled: &AtomicBool,
    on_event: &impl Fn(DictationEvent),
) -> Result<String> {
    while let Ok(samples) = audio.recv() {
        recognition.listen(&samples)?;
        // Catch up with everything recorded during the last pass before
        // starting another.
        for samples in audio.try_iter() {
            recognition.listen(&samples)?;
        }
        if let Some(transcript) = recognition.update() {
            on_event(DictationEvent::Transcript(transcript));
        }
    }
    if cancelled.load(Ordering::Relaxed) {
        return Ok(String::new());
    }
    recognition.finish()
}

/// Turns raw audio into a smooth loudness value at a steady rate.
#[derive(Debug)]
struct LevelMeter {
    peak_since_report: f32,
    last_report: Instant,
}

impl LevelMeter {
    const INTERVAL: Duration = Duration::from_millis(40);
    /// Quietest level shown, in dBFS. Anything below reads as silence.
    const FLOOR_DB: f32 = -55.0;

    /// Records a chunk and returns the loudest level since the previous
    /// report once per interval.
    fn measure(&mut self, samples: &[f32]) -> Option<f32> {
        self.peak_since_report = self
            .peak_since_report
            .max(loudness(samples, Self::FLOOR_DB));
        if self.last_report.elapsed() < Self::INTERVAL {
            return None;
        }
        self.last_report = Instant::now();
        Some(std::mem::take(&mut self.peak_since_report))
    }
}

impl Default for LevelMeter {
    fn default() -> Self {
        Self {
            peak_since_report: 0.0,
            last_report: Instant::now(),
        }
    }
}

/// RMS loudness mapped from `floor_db..=0` dBFS onto `0.0..=1.0`.
fn loudness(samples: &[f32], floor_db: f32) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }
    let mean_square = samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32;
    let db = 10.0 * mean_square.max(f32::MIN_POSITIVE).log10();
    ((db - floor_db) / -floor_db).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silence_is_zero() {
        assert_eq!(loudness(&[0.0; 160], -55.0), 0.0);
        assert_eq!(loudness(&[], -55.0), 0.0);
    }

    #[test]
    fn full_scale_is_one() {
        assert!((loudness(&[1.0, -1.0, 1.0, -1.0], -55.0) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn loudness_grows_with_amplitude() {
        let quiet = loudness(&[0.01; 160], -55.0);
        let loud = loudness(&[0.3; 160], -55.0);
        assert!(0.0 < quiet && quiet < loud && loud < 1.0);
    }
}
