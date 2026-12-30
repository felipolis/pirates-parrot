//! What the model heard in one pass over a stretch of speech, and where that
//! stretch can be cut in two once it has grown long.

use transcribe_cpp::Transcript;

use crate::resampler::MODEL_SAMPLE_RATE;

const SAMPLES_PER_MS: usize = MODEL_SAMPLE_RATE / 1000;

/// From this length on, a stretch is cut at the end of a sentence, so the time
/// each pass takes stays bounded however long the dictation gets.
const LONG: usize = 20 * MODEL_SAMPLE_RATE;
/// At this length it is cut even in the middle of a sentence. The model
/// listens to up to 35 s in one piece.
const TOO_LONG: usize = 30 * MODEL_SAMPLE_RATE;

/// Words that must follow a cut. The model closes whatever it hears last with
/// a full stop; only what comes next tells whether the sentence really ended.
const WORDS_AFTER_CUT: usize = 3;
/// Shortest pause that makes a clean cut, in samples.
const CLEAN_PAUSE: usize = 150 * SAMPLES_PER_MS;

/// The outcome of a pass.
#[derive(Debug, Default)]
pub(crate) struct Hearing {
    pub(crate) text: String,
    words: Vec<Word>,
}

/// Where a word is in the audio, in samples, and where it ends in the text.
#[derive(Debug)]
struct Word {
    start: usize,
    end: usize,
    text_end: usize,
}

/// A place between two words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Cut {
    /// Position in the audio, in samples.
    pub(crate) audio: usize,
    /// Position in the text, in bytes.
    pub(crate) text: usize,
}

impl From<Transcript> for Hearing {
    fn from(transcript: Transcript) -> Self {
        let text = transcript.text;
        let samples = |ms: i64| usize::try_from(ms).unwrap_or(0) * SAMPLES_PER_MS;
        let mut words = Vec::with_capacity(transcript.words.len());
        let mut searched = 0;
        for word in transcript.words {
            let Some(found) = text[searched..].find(&word.text) else {
                continue;
            };
            searched += found + word.text.len();
            words.push(Word {
                start: samples(word.t0_ms),
                end: samples(word.t1_ms),
                text_end: searched,
            });
        }
        Self { text, words }
    }
}

impl Hearing {
    /// Where to cut the `length` samples that were heard, if they are too many
    /// and there is a good place.
    pub(crate) fn cut(&self, length: usize) -> Option<Cut> {
        if length < LONG {
            return None;
        }
        let gaps = || {
            let candidates = self.words.len().saturating_sub(WORDS_AFTER_CUT);
            self.words[..candidates].iter().zip(&self.words[1..])
        };
        let pause = |(word, next): &(&Word, &Word)| next.start.saturating_sub(word.end);

        let sentence_end = gaps()
            .rfind(|gap| self.ends_sentence(gap.0) && pause(gap) >= CLEAN_PAUSE)
            .or_else(|| gaps().max_by_key(pause).filter(|_| length >= TOO_LONG));
        sentence_end.map(|(word, next)| Cut {
            audio: usize::midpoint(word.end, next.start),
            text: word.text_end,
        })
    }

    fn ends_sentence(&self, word: &Word) -> bool {
        self.text[..word.text_end].ends_with(['.', '?', '!', '。', '？', '！'])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Words said one per second, `pause` milliseconds of it in silence.
    fn hearing(text: &str, pause: i64) -> Hearing {
        let words = text
            .split(' ')
            .zip(0..)
            .map(|(word, second)| transcribe_cpp::Word {
                t0_ms: second * 1000,
                t1_ms: (second + 1) * 1000 - pause,
                text: word.to_owned(),
                ..Default::default()
            })
            .collect();
        Hearing::from(Transcript {
            text: text.to_owned(),
            words,
            ..Default::default()
        })
    }

    fn split(hearing: &Hearing, length: usize) -> Option<(&str, &str)> {
        let cut = hearing.cut(length)?;
        Some(hearing.text.split_at(cut.text))
    }

    #[test]
    fn short_speech_stays_whole() {
        assert_eq!(
            hearing("One. Two. Three. Four. Five.", 300).cut(LONG - 1),
            None
        );
    }

    #[test]
    fn long_speech_is_cut_after_the_last_sentence_with_words_after_it() {
        let hearing = hearing("One two. Three four. Five six seven. Eight nine.", 300);

        assert_eq!(
            split(&hearing, LONG),
            Some(("One two. Three four.", " Five six seven. Eight nine."))
        );
        assert_eq!(hearing.cut(LONG).unwrap().audio, 3_850 * SAMPLES_PER_MS);
    }

    #[test]
    fn a_sentence_that_runs_on_is_cut_only_when_there_is_no_choice() {
        let hearing = hearing("one two three four five six", 300);

        assert_eq!(hearing.cut(TOO_LONG - 1), None);
        assert!(hearing.cut(TOO_LONG).is_some());
    }

    #[test]
    fn sentences_said_in_one_breath_are_not_cut_early() {
        let hearing = hearing("One. Two. Three. Four. Five.", 0);

        assert_eq!(hearing.cut(LONG), None);
    }
}
