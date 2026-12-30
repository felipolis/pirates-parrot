//! The text of a dictation, corrected as the model hears more of it.

use serde::Serialize;

use crate::repetition::{hide_restart, remove_hesitation};

/// A dictation as it reads right now, to show while the user talks.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveTranscript {
    /// Words the model wrote the same way twice in a row. They rarely change.
    pub confirmed: String,
    /// The newest words, heard only once and still likely to change.
    pub tentative: String,
}

/// Everything recognized in a dictation so far.
#[derive(Debug, Default)]
pub(crate) struct Transcript {
    /// Text of the stretches of speech that are closed.
    closed: String,
    /// Text of the stretch the model still listens to again and again.
    open: String,
    live: LiveTranscript,
    /// The first word of the open stretch, as the model wrote it while it could
    /// still hear what comes before.
    first_open_word: String,
    /// What was shown last, to find the words two passes agree on.
    last_shown: String,
}

impl Transcript {
    /// Replaces the text of the open stretch. Returns what to show if it is
    /// not what is on display already.
    pub(crate) fn update(&mut self, open: String, speaking: bool) -> Option<LiveTranscript> {
        self.open = open;
        let text = self.text();
        let shown = if speaking {
            without_loose_end(&text)
        } else {
            &text
        };
        let confirmed = if speaking {
            agreed_length(shown, &self.last_shown)
        } else {
            // A pause gets a single pass, so there is nothing to compare with.
            shown.len()
        };
        let live = LiveTranscript {
            confirmed: shown[..confirmed].to_owned(),
            tentative: shown[confirmed..].trim_start().to_owned(),
        };
        self.last_shown = shown.to_owned();
        (live != self.live).then(|| {
            self.live = live.clone();
            live
        })
    }

    /// Settles the start of the open text, up to the byte `end`. The stretch
    /// goes on with the rest.
    pub(crate) fn close_until(&mut self, end: usize) {
        let rest = self.open.split_off(end);
        self.closed = join(&self.closed, &self.open);
        self.open = rest.trim_start().to_owned();
        self.first_open_word = first_word(&self.open).to_owned();
    }

    /// The whole dictation, clean of hesitation.
    pub(crate) fn text(&self) -> String {
        let first = first_word(&self.open);
        // A stretch that starts in the middle of a sentence must not get the
        // capital letter the model gives to whatever it hears first.
        let open = if first.to_lowercase() == self.first_open_word.to_lowercase() {
            format!("{}{}", self.first_open_word, &self.open[first.len()..])
        } else {
            self.open.clone()
        };
        remove_hesitation(&join(&self.closed, &open))
    }
}

/// The first word of a text, without its punctuation.
fn first_word(text: &str) -> &str {
    let word = text.split_whitespace().next().unwrap_or_default();
    word.trim_end_matches(|c: char| !c.is_alphanumeric())
}

fn join(first: &str, second: &str) -> String {
    format!("{first} {second}").trim().to_owned()
}

/// Drops what the model makes up at the end of a sentence that is still being
/// said: it closes it with a full stop, and starts repeated phrases again.
fn without_loose_end(text: &str) -> &str {
    hide_restart(text).trim_end_matches(['.', ',', '?', '!', '…', ' '])
}

/// Length of the start of `text` that has the same words as `previous`,
/// whatever their punctuation.
fn agreed_length(text: &str, previous: &str) -> usize {
    let spoken = |word: &str| -> String {
        word.chars()
            .filter(|c| c.is_alphanumeric())
            .flat_map(char::to_lowercase)
            .collect()
    };
    text.split_whitespace()
        .zip(previous.split_whitespace())
        .take_while(|(word, before)| spoken(word) == spoken(before))
        .last()
        .map_or(0, |(word, _)| {
            word.as_ptr() as usize - text.as_ptr() as usize + word.len()
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn live(confirmed: &str, tentative: &str) -> Option<LiveTranscript> {
        Some(LiveTranscript {
            confirmed: confirmed.to_owned(),
            tentative: tentative.to_owned(),
        })
    }

    #[test]
    fn confirms_the_words_two_passes_agree_on() {
        let mut transcript = Transcript::default();

        assert_eq!(
            transcript.update("Preciso fazer um caminho.".to_owned(), true),
            live("", "Preciso fazer um caminho")
        );
        assert_eq!(
            transcript.update("Preciso fazer um commit na".to_owned(), true),
            live("Preciso fazer um", "commit na")
        );
        assert_eq!(
            transcript.update("Preciso fazer um commit na branch.".to_owned(), true),
            live("Preciso fazer um commit na", "branch")
        );
    }

    #[test]
    fn a_pause_confirms_everything_with_its_punctuation() {
        let mut transcript = Transcript::default();
        transcript.update("Ahoy".to_owned(), true);

        assert_eq!(
            transcript.update("Ahoy there!".to_owned(), false),
            live("Ahoy there!", "")
        );
    }

    #[test]
    fn reports_only_real_changes() {
        let mut transcript = Transcript::default();
        transcript.update("Ahoy.".to_owned(), true);

        assert_eq!(
            transcript.update("Ahoy...".to_owned(), true),
            live("Ahoy", "")
        );
        assert_eq!(transcript.update("Ahoy.".to_owned(), true), None);
    }

    #[test]
    fn repeated_phrases_never_show_up_while_talking() {
        let mut transcript = Transcript::default();
        transcript.update("Entender por que o".to_owned(), true);
        transcript.update("Entender por que o".to_owned(), true);

        for heard in [
            "Entender por que o por que",
            "Entender por que o. Por que o.",
        ] {
            assert_eq!(transcript.update(heard.to_owned(), true), None);
        }
    }

    #[test]
    fn goes_on_after_a_cut_between_sentences() {
        let mut transcript = Transcript::default();
        transcript.update("First one. Second".to_owned(), true);
        transcript.close_until("First one.".len());
        assert_eq!(transcript.text(), "First one. Second");

        transcript.update("Second one.".to_owned(), false);
        assert_eq!(transcript.text(), "First one. Second one.");
    }

    #[test]
    fn a_cut_in_the_middle_of_a_sentence_leaves_no_trace() {
        let mut transcript = Transcript::default();
        transcript.update("Uma forma de poder organizar um projeto".to_owned(), true);
        transcript.close_until("Uma forma de poder".len());

        transcript.update("Organizar um projeto profissional.".to_owned(), false);
        assert_eq!(
            transcript.text(),
            "Uma forma de poder organizar um projeto profissional."
        );
    }
}
