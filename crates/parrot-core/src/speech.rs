//! Tells speech from silence and keeps the stretch of a dictation the model
//! still has to listen to.

use transcribe_cpp::{Model, VadSession};

use crate::error::Result;
use crate::resampler::MODEL_SAMPLE_RATE;

/// Samples the detector judges at a time: 32 ms.
const FRAME: usize = 512;
/// How sure the detector must be that someone started to talk, and how unsure
/// before they count as quiet again. Silero's own defaults.
const SPEECH_STARTS: f32 = 0.5;
const SPEECH_ENDS: f32 = 0.35;

/// Silence kept before the first word and after the last one. More silence at
/// the end made the model close sentences with a question mark ("commit?") in
/// our recordings; from 0.2 to 0.4 s it never did.
const PADDING: usize = frames(0.3);
/// Longest silence kept between words. The rest carries nothing and only
/// makes every pass over the audio slower.
const LONGEST_PAUSE: usize = frames(1.0);

/// Whole detector frames in `seconds`, in samples.
const fn frames(seconds: f32) -> usize {
    (seconds * MODEL_SAMPLE_RATE as f32) as usize / FRAME * FRAME
}

/// Listens for a voice in a stream of audio.
#[derive(Debug)]
pub(crate) struct SpeechDetector {
    session: VadSession,
    /// Audio the detector has not judged yet, always less than a frame.
    waiting: Vec<f32>,
    speaking: bool,
}

impl SpeechDetector {
    pub(crate) fn new(model: &Model) -> Result<Self> {
        Ok(Self {
            session: model.vad_session()?,
            waiting: Vec::new(),
            speaking: false,
        })
    }

    /// Judges the next piece of audio and hands every whole frame to `stretch`.
    /// Returns how much of it was speech, in samples.
    pub(crate) fn listen(&mut self, samples: &[f32], stretch: &mut Stretch) -> Result<usize> {
        self.waiting.extend_from_slice(samples);
        let mut speech = 0;
        let judged = self.session.stream_feed(samples)?.probs;
        for (frame, probability) in self.waiting.as_chunks::<FRAME>().0.iter().zip(&judged) {
            let threshold = if self.speaking {
                SPEECH_ENDS
            } else {
                SPEECH_STARTS
            };
            self.speaking = *probability >= threshold;
            stretch.push(frame, self.speaking);
            if self.speaking {
                speech += frame.len();
            }
        }
        self.waiting.drain(..judged.len() * FRAME);
        Ok(speech)
    }
}

/// The part of a dictation that is still open to correction: everything said
/// since the last cut, without the silence around it.
#[derive(Debug, Default)]
pub(crate) struct Stretch {
    audio: Vec<f32>,
    /// Where the last word ends in `audio`; zero while nothing was said.
    speech_end: usize,
    /// Length of the silence since then, including what was not kept.
    silence: usize,
}

impl Stretch {
    fn push(&mut self, frame: &[f32], speech: bool) {
        if speech {
            self.audio.extend_from_slice(frame);
            self.speech_end = self.audio.len();
            self.silence = 0;
            return;
        }

        self.audio.extend_from_slice(frame);
        self.silence += frame.len();
        // Too much silence is taken from its middle: the edges hold the soft
        // start and end of the words around it.
        let (kept_after_word, longest) = if self.has_speech() {
            (LONGEST_PAUSE / 2, LONGEST_PAUSE)
        } else {
            (0, PADDING)
        };
        if self.audio.len() - self.speech_end > longest {
            let start = self.speech_end + kept_after_word;
            self.audio.drain(start..start + frame.len());
        }
    }

    pub(crate) fn has_speech(&self) -> bool {
        self.speech_end > 0
    }

    /// Whether the speaker is in the middle of something, as opposed to having
    /// paused.
    pub(crate) fn is_speaking(&self) -> bool {
        self.has_speech() && self.silence < PADDING
    }

    /// The speech so far, with a little silence on each side.
    pub(crate) fn audio(&self) -> &[f32] {
        &self.audio[..self.audio.len().min(self.speech_end + PADDING)]
    }

    /// Forgets the audio before `cut`; the stretch goes on with the rest.
    pub(crate) fn forget_before(&mut self, cut: usize) {
        self.audio.drain(..cut);
        self.speech_end = self.speech_end.saturating_sub(cut);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SPEECH: [f32; FRAME] = [0.5; FRAME];
    const SILENCE: [f32; FRAME] = [0.0; FRAME];

    fn say(stretch: &mut Stretch, seconds: f32) {
        for _ in 0..frames(seconds) / FRAME {
            stretch.push(&SPEECH, true);
        }
    }

    fn wait(stretch: &mut Stretch, seconds: f32) {
        for _ in 0..frames(seconds) / FRAME {
            stretch.push(&SILENCE, false);
        }
    }

    #[test]
    fn silence_alone_is_not_speech() {
        let mut stretch = Stretch::default();
        wait(&mut stretch, 10.0);

        assert!(!stretch.has_speech());
        assert!(!stretch.is_speaking());
        assert_eq!(stretch.audio().len(), PADDING);
    }

    #[test]
    fn trims_the_silence_around_speech() {
        let mut stretch = Stretch::default();
        wait(&mut stretch, 5.0);
        say(&mut stretch, 2.0);
        wait(&mut stretch, 5.0);

        assert_eq!(stretch.audio().len(), PADDING + frames(2.0) + PADDING);
        assert!(!stretch.is_speaking());
    }

    #[test]
    fn shortens_long_pauses_between_words() {
        let mut stretch = Stretch::default();
        say(&mut stretch, 1.0);
        wait(&mut stretch, 8.0);
        say(&mut stretch, 1.0);

        assert_eq!(stretch.audio().len(), 2 * frames(1.0) + LONGEST_PAUSE);
        assert!(stretch.is_speaking());
    }

    #[test]
    fn goes_on_with_the_audio_after_a_cut() {
        let mut stretch = Stretch::default();
        say(&mut stretch, 5.0);

        stretch.forget_before(frames(3.0));

        assert_eq!(stretch.audio().len(), frames(5.0) - frames(3.0));
        assert!(stretch.is_speaking());
    }
}
