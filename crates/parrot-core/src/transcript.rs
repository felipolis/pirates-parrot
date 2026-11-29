//! The text of a dictation as the recognizer reports it, cleaned up for display.

/// Text recognized so far in a dictation.
///
/// A dictation is one continuous recognition stream, so the recognizer always
/// reports the whole text; recent words may still change as more audio comes.
#[derive(Debug, Default)]
pub(crate) struct Transcript {
    text: String,
}

impl Transcript {
    /// Takes the recognizer's latest text. Returns whether the text changed.
    pub(crate) fn update(&mut self, recognized: &str) -> bool {
        let text = normalize_whitespace(recognized);
        if text == self.text {
            return false;
        }
        self.text = text;
        true
    }

    pub(crate) fn text(&self) -> &str {
        &self.text
    }
}

/// Trims and collapses whitespace runs. The recognizer strips the language tag
/// the model writes after each sentence, which leaves a doubled space behind.
fn normalize_whitespace(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_only_real_changes() {
        let mut transcript = Transcript::default();

        assert!(transcript.update("Ahoy"));
        assert!(!transcript.update("Ahoy "));
        assert!(transcript.update("Ahoy there"));
    }

    #[test]
    fn collapses_whitespace_left_by_removed_tags() {
        let mut transcript = Transcript::default();
        transcript.update(" Tudo bem.  Eu  queria ");

        assert_eq!(transcript.text(), "Tudo bem. Eu queria");
    }

    #[test]
    fn whitespace_only_is_empty() {
        let mut transcript = Transcript::default();

        assert!(!transcript.update("   "));
        assert_eq!(transcript.text(), "");
    }
}
