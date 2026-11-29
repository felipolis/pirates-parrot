//! The loaded speech model and the recognition streams it serves.

use std::path::Path;
use std::sync::Arc;

use sherpa_onnx::{OnlineRecognizer, OnlineRecognizerConfig, OnlineStream};

use crate::error::{Error, Result};
use crate::language::Language;
use crate::models::ModelFiles;
use crate::transcript::Transcript;

/// Silence fed before the first audio so the encoder has left context for the
/// very first word.
const LEADING_PADDING_SECONDS: f32 = 0.3;
/// Silence appended when a dictation ends so the streaming encoder has enough
/// right context to emit the last words and the closing punctuation. The
/// recognizer only decodes a full encoder window (1.21 s for the slowest
/// model), never the partial one at the end, so the padding must exceed it;
/// with less, decoding stops before the final mark (k2-fsa/sherpa-onnx#4300).
const TAIL_PADDING_SECONDS: f32 = 1.6;

/// Penalty on the blank symbol during decoding. Without it, the model often
/// holds back the punctuation that ends a sentence when silence follows, so
/// dictations spoken one sentence at a time came out unpunctuated. With 2.0 it
/// closes sentences reliably (k2-fsa/sherpa-onnx#4300); lower values were
/// less reliable in our tests, and 1.5 also dropped words.
const BLANK_PENALTY: f32 = 2.0;

/// A loaded speech model, ready to transcribe.
///
/// Loading takes a few seconds and several hundred megabytes of memory, so a
/// single instance is shared by every dictation.
pub struct Transcriber {
    recognizer: OnlineRecognizer,
}

impl std::fmt::Debug for Transcriber {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Transcriber").finish_non_exhaustive()
    }
}

impl Transcriber {
    /// Loads the model in `files`. Takes a few seconds.
    pub fn load(files: &ModelFiles) -> Result<Self> {
        let mut config = OnlineRecognizerConfig::default();
        config.model_config.transducer.encoder = Some(utf8_path(&files.encoder)?);
        config.model_config.transducer.decoder = Some(utf8_path(&files.decoder)?);
        config.model_config.transducer.joiner = Some(utf8_path(&files.joiner)?);
        config.model_config.tokens = Some(utf8_path(&files.tokens)?);
        config.model_config.num_threads = inference_threads();
        config.decoding_method = Some("greedy_search".to_owned());
        config.blank_penalty = BLANK_PENALTY;
        // Endpointing stays off (the default): each dictation is one stream.
        // Resetting the stream at pauses loses the punctuation that closes the
        // sentence before them, which the model writes as the pause goes on,
        // and the cache-aware encoder needs no resets on long streams.

        let recognizer = OnlineRecognizer::create(&config)
            .ok_or_else(|| Error::ModelLoad(files.encoder.clone()))?;
        Ok(Self { recognizer })
    }

    /// Opens a new recognition stream for speech in `language`, recorded at
    /// `sample_rate`. The recognizer resamples to the rate the model expects.
    pub fn start_recognition(
        self: &Arc<Self>,
        language: Language,
        sample_rate: u32,
    ) -> Recognition {
        let stream = self.recognizer.create_stream();
        stream.set_option("language", language.code());
        let recognition = Recognition {
            transcriber: Arc::clone(self),
            stream,
            transcript: Transcript::default(),
            sample_rate: i32::try_from(sample_rate)
                .expect("audio sample rates are far below i32::MAX"),
        };
        recognition.feed_silence(LEADING_PADDING_SECONDS);
        recognition
    }
}

/// One ongoing transcription: audio goes in, text comes out incrementally.
pub struct Recognition {
    transcriber: Arc<Transcriber>,
    stream: OnlineStream,
    transcript: Transcript,
    /// The stream rejects a change of sample rate, so it is fixed at creation.
    sample_rate: i32,
}

impl std::fmt::Debug for Recognition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Recognition")
            .field("transcript", &self.transcript)
            .finish_non_exhaustive()
    }
}

impl Recognition {
    /// Feeds mono samples in `-1.0..=1.0`, recorded at the sample rate given
    /// when the recognition started, and decodes whatever is ready. Returns
    /// whether the transcript changed.
    pub fn accept(&mut self, samples: &[f32]) -> bool {
        self.stream.accept_waveform(self.sample_rate, samples);
        self.decode_ready()
    }

    /// The transcript so far.
    pub fn text(&self) -> String {
        self.transcript.text().to_owned()
    }

    /// Flushes the audio still buffered in the model and returns the final
    /// transcript.
    pub fn finish(mut self) -> String {
        self.feed_silence(TAIL_PADDING_SECONDS);
        self.stream.input_finished();
        self.decode_ready();
        self.text()
    }

    fn feed_silence(&self, seconds: f32) {
        let len = (seconds * self.sample_rate as f32) as usize;
        self.stream
            .accept_waveform(self.sample_rate, &vec![0.0; len]);
    }

    /// Decodes every complete chunk waiting in the stream. Returns whether the
    /// transcript changed.
    fn decode_ready(&mut self) -> bool {
        let recognizer = &self.transcriber.recognizer;
        // Audio arrives in buffers of a few milliseconds, but the model only
        // decodes whole chunks; the result, which covers the entire dictation,
        // is only read again when a chunk was decoded.
        let mut decoded = false;
        while recognizer.is_ready(&self.stream) {
            recognizer.decode(&self.stream);
            decoded = true;
        }
        if !decoded {
            return false;
        }
        match recognizer.get_result(&self.stream) {
            Some(result) => self.transcript.update(&result.text),
            None => {
                // Keeping the text so far beats wiping the user's dictation.
                log::error!("the recognizer returned no readable result; keeping the transcript");
                false
            }
        }
    }
}

/// Threads used by ONNX Runtime. Half the cores, capped at four: beyond that
/// a single streaming decode gains little and the rest of the desktop suffers.
fn inference_threads() -> i32 {
    std::thread::available_parallelism().map_or(2, |cores| (cores.get() / 2).clamp(1, 4) as i32)
}

fn utf8_path(path: &Path) -> Result<String> {
    path.to_str()
        .map(str::to_owned)
        .ok_or_else(|| Error::NonUtf8Path(path.to_owned()))
}
