//! Languages a dictation can be transcribed in.

use serde::{Deserialize, Serialize};

/// Declares [`Language`] from a single table so that the variant, the code sent
/// to the model and the human-readable name never drift apart. The last column
/// has the regional codes that settings files of versions up to 0.3 may hold.
macro_rules! languages {
    ($($variant:ident => $code:literal, $name:literal, [$($regional:literal),*];)+) => {
        /// The language spoken during a dictation: those the speech models know,
        /// plus automatic detection.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
        pub enum Language {
            #[default]
            #[serde(rename = "auto")]
            Auto,
            $(
                #[serde(rename = $code $(, alias = $regional)*)]
                $variant,
            )+
        }

        impl Language {
            /// Every selectable language, automatic detection first.
            pub const ALL: &[Self] = &[Self::Auto, $(Self::$variant),+];

            /// Code the models know the language by, such as `pt`, or `None` to
            /// let them detect it.
            pub const fn code(self) -> Option<&'static str> {
                match self {
                    Self::Auto => None,
                    $(Self::$variant => Some($code),)+
                }
            }

            /// Parses a code as returned by [`Language::code`].
            pub fn from_code(code: &str) -> Option<Self> {
                Self::ALL
                    .iter()
                    .copied()
                    .find(|language| language.code() == Some(code))
            }

            /// Name shown to the user.
            pub const fn display_name(self) -> &'static str {
                match self {
                    Self::Auto => "Detect automatically",
                    $(Self::$variant => $name,)+
                }
            }
        }
    };
}

languages! {
    Arabic => "ar", "Arabic", ["ar-AR"];
    Chinese => "zh", "Chinese", [];
    Dutch => "nl", "Dutch", ["nl-NL"];
    English => "en", "English", ["en-GB", "en-US"];
    French => "fr", "French", ["fr-CA", "fr-FR"];
    German => "de", "German", ["de-DE"];
    Greek => "el", "Greek", [];
    Italian => "it", "Italian", ["it-IT"];
    Japanese => "ja", "Japanese", ["ja-JP"];
    Korean => "ko", "Korean", ["ko-KR"];
    Polish => "pl", "Polish", [];
    Portuguese => "pt", "Portuguese", ["pt-BR", "pt-PT"];
    Spanish => "es", "Spanish", ["es-ES", "es-US"];
    Vietnamese => "vi", "Vietnamese", ["vi-VN"];
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn codes_are_unique() {
        let codes: HashSet<_> = Language::ALL.iter().map(|l| l.code()).collect();
        assert_eq!(codes.len(), Language::ALL.len());
    }

    #[test]
    fn serializes_as_its_code() {
        for &language in Language::ALL {
            let json = serde_json::to_string(&language).unwrap();
            let code = language.code().unwrap_or("auto");
            assert_eq!(json, format!("\"{code}\""));
            assert_eq!(serde_json::from_str::<Language>(&json).unwrap(), language);
        }
    }

    #[test]
    fn reads_the_regional_codes_of_older_versions() {
        for (code, language) in [
            ("pt-BR", Language::Portuguese),
            ("pt-PT", Language::Portuguese),
            ("en-US", Language::English),
        ] {
            let json = format!("\"{code}\"");
            assert_eq!(serde_json::from_str::<Language>(&json).unwrap(), language);
        }
    }

    #[test]
    fn defaults_to_automatic_detection() {
        assert_eq!(Language::default(), Language::Auto);
    }
}
