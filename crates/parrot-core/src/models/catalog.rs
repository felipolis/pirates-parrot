//! The speech models the app can download, with where to get them and how
//! to verify them.

use crate::processor::Processor;

/// Identifies one of the speech models Pirate's Parrot can run.
///
/// Both are Cohere Transcribe 2, in two sizes. The user never has to choose:
/// the computer decides which one keeps up with live speech.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelId {
    /// 2 billion parameters, for graphics cards.
    CohereTranscribe2,
    /// 450 million parameters, for everything else.
    CohereTranscribe2Nano,
}

/// Static description of a downloadable model.
#[derive(Debug)]
pub struct ModelSpec {
    /// Name shown to the user.
    pub name: &'static str,
    /// Folder the model is installed in. It names the exact files, so a future
    /// release never passes for this one.
    pub(crate) folder: &'static str,
    /// Turns speech into text.
    pub(crate) speech: ModelFile,
    /// Tells speech from silence.
    pub(crate) detector: ModelFile,
}

/// A file to download, pinned to one exact version.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ModelFile {
    pub(crate) url: &'static str,
    /// Exact size in bytes.
    pub(crate) size: u64,
    /// Lowercase hex SHA-256.
    pub(crate) sha256: &'static str,
}

/// The conversions to GGUF made by the authors of transcribe.cpp, at a fixed
/// revision of each repository.
macro_rules! gguf_url {
    ($repository:literal, $revision:literal, $file:literal) => {
        concat!(
            "https://huggingface.co/handy-computer/",
            $repository,
            "/resolve/",
            $revision,
            "/",
            $file
        )
    };
}

const SILERO_VAD: ModelFile = ModelFile {
    url: gguf_url!(
        "silero-vad-v6.2-gguf",
        "a9b2d61c20ae4ddf3644edb34969e8185a485448",
        "silero-vad-v6.2-F32.gguf"
    ),
    size: 1_241_056,
    sha256: "0d871a800c420fdd5d1b17a3aea4296d1c39608f0ff4a9295eb76457eb1c88e6",
};

static COHERE_TRANSCRIBE_2: ModelSpec = ModelSpec {
    name: "Cohere Transcribe 2",
    folder: "cohere-transcribe-2.0-q8",
    speech: ModelFile {
        url: gguf_url!(
            "cohere-transcribe-2.0-gguf",
            "c5ee570b152bafdede71a08da15a10526d889209",
            "cohere-transcribe-2.0-Q8_0.gguf"
        ),
        size: 2_352_361_856,
        sha256: "5541edf296d1c2eac72aa299d653ad750dc1161c8986e1a3df560c3f1507d9ca",
    },
    detector: SILERO_VAD,
};

static COHERE_TRANSCRIBE_2_NANO: ModelSpec = ModelSpec {
    name: "Cohere Transcribe 2 Nano",
    folder: "cohere-transcribe-2.0-nano-q8",
    speech: ModelFile {
        url: gguf_url!(
            "cohere-transcribe-2.0-nano-gguf",
            "e964315c3683c5c767418452ccce0819f455ac11",
            "cohere-transcribe-2.0-nano-Q8_0.gguf"
        ),
        size: 527_797_280,
        sha256: "2afb16bce03e75f2c25aefc3dbc0eaba8734a98a6ddb3bba50147d6b6fcbcd89",
    },
    detector: SILERO_VAD,
};

impl ModelId {
    pub(crate) const ALL: &[Self] = &[Self::CohereTranscribe2, Self::CohereTranscribe2Nano];

    /// The most accurate model that keeps up with live speech on `processor`.
    pub fn best_for(processor: &Processor) -> Self {
        if processor.runs_large_model() {
            Self::CohereTranscribe2
        } else {
            Self::CohereTranscribe2Nano
        }
    }

    /// The model's description in the catalog.
    pub fn spec(self) -> &'static ModelSpec {
        match self {
            Self::CohereTranscribe2 => &COHERE_TRANSCRIBE_2,
            Self::CohereTranscribe2Nano => &COHERE_TRANSCRIBE_2_NANO,
        }
    }
}

impl ModelSpec {
    /// Bytes to download to install the model.
    pub fn download_size(&self) -> u64 {
        self.speech.size + self.detector.size
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_model_has_its_own_folder() {
        assert_ne!(COHERE_TRANSCRIBE_2.folder, COHERE_TRANSCRIBE_2_NANO.folder);
    }

    #[test]
    fn downloads_are_pinned() {
        for id in ModelId::ALL {
            for file in [id.spec().speech, id.spec().detector] {
                assert!(!file.url.contains("/main/"));
                assert_eq!(file.sha256.len(), 64);
                assert!(
                    file.sha256
                        .bytes()
                        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
                );
            }
        }
    }
}
