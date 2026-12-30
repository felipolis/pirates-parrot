//! Core engine of Pirate's Parrot.
//!
//! This crate knows nothing about windows, tray icons or hotkeys. It owns the
//! pieces that turn microphone audio into text:
//!
//! - [`Processor`] finds what to run a speech model on, which decides the model.
//! - [`ModelStore`] downloads, verifies and installs speech models.
//! - [`Transcriber`] loads a model and starts [`Recognition`]s.
//! - [`Dictation`] wires the microphone to a recognition on background threads
//!   and reports progress through [`DictationEvent`]s.

mod audio;
mod dictation;
mod error;
mod hearing;
mod language;
mod models;
mod processor;
mod repetition;
mod resampler;
mod speech;
mod transcriber;
mod transcript;

pub use audio::{InputDevice, list_input_devices};
pub use dictation::{Dictation, DictationEvent, DictationOptions};
pub use error::{Error, Result};
pub use language::Language;
pub use models::{DownloadProgress, ModelFiles, ModelId, ModelSpec, ModelStore};
pub use processor::Processor;
pub use transcriber::{Interrupter, Recognition, Transcriber};
pub use transcript::LiveTranscript;
