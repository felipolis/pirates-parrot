//! The loaded speech model and the recognitions it serves.

use std::sync::Arc;

use transcribe_cpp::{
    Backend, CancelToken, Model, ModelOptions, RunOptions, Session, TimestampKind, TranscriptStyle,
};

use crate::error::{Error, Result};
use crate::hearing::Hearing;
use crate::language::Language;
use crate::models::ModelFiles;
use crate::processor::Processor;
use crate::resampler::{MODEL_SAMPLE_RATE, Resampler};
use crate::speech::{SpeechDetector, Stretch};
use crate::transcript::{LiveTranscript, Transcript};

/// New audio that is worth another pass while someone talks. A pass over ten
/// seconds of speech takes about 0.1 s on a recent graphics card and up to
/// 0.6 s on a processor; slower computers simply hear more between two passes.
const UPDATE_INTERVAL: usize = MODEL_SAMPLE_RATE * 2 / 5;

/// A loaded speech model, ready to transcribe.
///
/// Loading takes a few seconds and up to three gigabytes of memory, so a
/// single instance is shared by every dictation.
#[derive(Debug)]
pub struct Transcriber {
    speech: Model,
    detector: Model,
}

impl Transcriber {
    /// Loads the model in `files` into `processor`. Takes a few seconds.
    pub fn load(files: &ModelFiles, processor: &Processor) -> Result<Self> {
        let speech = Model::load_with(
            &files.speech,
            &ModelOptions {
                device: Some(processor.device().clone()),
                ..ModelOptions::default()
            },
        )?;
        // It takes a thousandth of real time; not worth a trip to the
        // graphics card.
        let detector = Model::load_with(
            &files.detector,
            &ModelOptions {
                backend: Backend::Cpu,
                ..ModelOptions::default()
            },
        )?;
        let transcriber = Self { speech, detector };
        if processor.is_graphics() {
            transcriber.warm_up()?;
        }
        Ok(transcriber)
    }

    /// Transcribes noise of several lengths. The first time a graphics driver
    /// meets speech of a certain length, it prepares the model for it, which
    /// took up to 2.5 s in our measurements. Better now than in the middle of
    /// the first dictation; from then on the driver remembers.
    fn warm_up(&self) -> Result<()> {
        let mut session = self.speech.session()?;
        let options = run_options(Language::Auto);
        for seconds in [1, 2, 3, 6, 11, 29] {
            // Any sound will do. Repeating a few levels makes a quiet hum.
            let noise: Vec<f32> = (0..seconds * MODEL_SAMPLE_RATE)
                .map(|i| (i % 100) as f32 / 1000.0)
                .collect();
            hear(&mut session, &noise, &options)?;
        }
        Ok(())
    }

    /// Starts recognizing speech in `language`, recorded at `sample_rate`.
    pub fn start_recognition(
        self: &Arc<Self>,
        language: Language,
        sample_rate: u32,
    ) -> Result<Recognition> {
        let interrupt = CancelToken::new();
        let mut session = self.speech.session()?;
        session.set_cancel_token(&interrupt);
        Ok(Recognition {
            session,
            interrupt,
            options: run_options(language),
            resampler: Resampler::new(sample_rate)?,
            detector: SpeechDetector::new(&self.detector)?,
            stretch: Stretch::default(),
            unheard: 0,
            is_current: true,
            transcript: Transcript::default(),
        })
    }
}

/// One ongoing transcription.
///
/// The model has no memory between passes: it listens to the whole open
/// stretch of speech again every time, so later words correct earlier ones.
#[derive(Debug)]
pub struct Recognition {
    session: Session,
    interrupt: CancelToken,
    options: RunOptions,
    resampler: Resampler,
    detector: SpeechDetector,
    stretch: Stretch,
    /// Speech no pass has covered yet, in samples.
    unheard: usize,
    /// Whether the transcript covers all the speech in the stretch.
    is_current: bool,
    transcript: Transcript,
}

impl Recognition {
    /// Takes the next mono samples in `-1.0..=1.0`, without transcribing them
    /// yet.
    pub fn listen(&mut self, samples: &[f32]) -> Result<()> {
        let samples = self.resampler.process(samples)?;
        self.hear_speech(&samples)
    }

    fn hear_speech(&mut self, samples: &[f32]) -> Result<()> {
        let speech = self.detector.listen(samples, &mut self.stretch)?;
        self.unheard += speech;
        self.is_current &= speech == 0;
        Ok(())
    }

    /// Transcribes again if there is enough new speech, or a pause to complete
    /// the sentence in. Returns the transcript if it changed.
    pub fn update(&mut self) -> Option<LiveTranscript> {
        let speaking = self.stretch.is_speaking();
        let is_due = self.unheard >= UPDATE_INTERVAL || (self.unheard > 0 && !speaking);
        let mut live = None;
        if is_due {
            match self.transcribe_stretch() {
                Ok(heard) => {
                    let cut = heard.cut(self.stretch.audio().len());
                    live = self.transcript.update(heard.text, speaking);
                    // Later passes start after what is settled.
                    if let Some(cut) = cut {
                        self.transcript.close_until(cut.text);
                        self.stretch.forget_before(cut.audio);
                    }
                }
                Err(Error::Interrupted) => {}
                // The next pass hears the same speech again.
                Err(error) => log::warn!("could not transcribe the last words yet: {error}"),
            }
        }
        live
    }

    /// A handle that makes the pass under way stop early. Passes made by
    /// [`Self::finish`] ignore it.
    pub fn interrupter(&self) -> Interrupter {
        Interrupter(self.interrupt.clone())
    }

    /// Transcribes whatever is left and returns the final text.
    pub fn finish(mut self) -> Result<String> {
        self.session.clear_cancel_token();
        let rest = self.resampler.flush()?;
        self.hear_speech(&rest)?;
        if !self.is_current {
            match self.transcribe_stretch() {
                Ok(heard) => {
                    self.transcript.update(heard.text, false);
                }
                Err(error) if self.transcript.text().is_empty() => return Err(error),
                Err(error) => {
                    // The text so far beats losing the dictation.
                    log::error!("could not transcribe the last words: {error}");
                }
            }
        }
        Ok(self.transcript.text())
    }

    fn transcribe_stretch(&mut self) -> Result<Hearing> {
        self.unheard = 0;
        self.is_current = false;
        let heard = hear(&mut self.session, self.stretch.audio(), &self.options)?;
        self.is_current = true;
        Ok(heard)
    }
}

/// Makes a [`Recognition`] stop the pass it is making.
#[derive(Debug, Clone)]
pub struct Interrupter(CancelToken);

impl Interrupter {
    /// Interrupts the pass under way and every later one, except the last.
    pub fn interrupt(&self) {
        self.0.cancel();
    }
}

fn run_options(language: Language) -> RunOptions {
    RunOptions {
        language: language.code().map(str::to_owned),
        timestamps: TimestampKind::Word,
        // Leaves out the "um"s and other fillers.
        transcript_style: TranscriptStyle::Clean,
        ..RunOptions::default()
    }
}

fn hear(session: &mut Session, audio: &[f32], options: &RunOptions) -> Result<Hearing> {
    match session.run(audio, options) {
        Ok(transcript) => Ok(transcript.into()),
        Err(transcribe_cpp::Error::Aborted { .. }) => Err(Error::Interrupted),
        // The model can get stuck repeating itself; what it wrote before that
        // is still what was said.
        Err(error) => match error.partial() {
            Some(transcript) => {
                log::warn!("a pass ended early: {error}");
                Ok(transcript.clone().into())
            }
            None => Err(error.into()),
        },
    }
}
