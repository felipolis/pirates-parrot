//! Removes what people repeat while they look for the next word: "I want the,
//! I want the, I want the button" becomes "I want the button".
//!
//! Repetition is also how people insist ("very, very good"), so a phrase said
//! twice only counts as hesitation when it stops where no thought can end, at
//! an article or a preposition for example. When in doubt, the words stay.
//!
//! The word lists cover English, Portuguese, Spanish, French and Italian.
//! Words that mean something else in one of them, where repeating is normal
//! ("no" is "in the" in Portuguese), are left out.

/// Longest phrase recognized as repeated, in words.
const LONGEST_PHRASE: usize = 6;

/// Articles, prepositions and conjunctions: they always announce another word.
const ANNOUNCING: &[&str] = &[
    // English
    "the", "a", "an", "of", "and", "or", "but", "because", "my", // Portuguese
    "o", "os", "as", "de", "do", "da", "dos", "das", "em", "na", "nas", "num", "numa", "ao", "aos",
    "à", "às", "pro", "pra", "pros", "pras", "pelo", "pela", "com", "sem", "e", "ou", "mas",
    "porque", // Spanish
    "el", "los", "las", "del", "al", "en", "con", "y", "pero", // French
    "le", "les", "des", "du", "et", "mais", // Italian
    "il", "lo", "gli", "di", "ma",
];

/// Subjects and "one": they start a thought, but can also close a sentence,
/// as in "It was I. I called."
const STARTING: &[&str] = &[
    "i", "he", "she", "we", "they", "eu", "um", "uma", "uns", "umas", "yo", "un", "una", "une",
    "je", "io",
];

/// Words that can be said twice in a row on purpose ("ele para para pensar",
/// "log in in the morning"), but never close a longer phrase.
const LINKING: &[&str] = &[
    "to", "in", "on", "at", "for", "with", "that", "if", "is", "are", "que", "se", "para", "por",
    "no", "nos", "é", "está", "la", "che", "per", "est",
];

/// Removes hesitation from `text`, whose words are separated by whitespace.
pub(crate) fn remove_hesitation(text: &str) -> String {
    let mut said: Vec<String> = Vec::new();
    let mut words = text.split_whitespace().peekable();
    while let Some(word) = words.next() {
        if words.peek().is_some_and(|next| is_broken_off(word, next)) {
            continue;
        }
        said.push(word.to_owned());
        let repeated = (1..=LONGEST_PHRASE)
            .rev()
            .find(|&size| ends_with_hesitation(&said, size));
        if let Some(size) = repeated {
            said.truncate(said.len() - size);
            if let Some(last) = said.last_mut() {
                // The first time keeps its capital letter; the punctuation is
                // that of the last time, which the sentence goes on from.
                *last = format!("{}{}", without_punctuation(last), punctuation(word));
            }
        }
    }
    said.join(" ")
}

/// Hides the start of a phrase that is being said again. While someone talks,
/// it cannot be told yet whether "the big the" goes on as "the big the big",
/// and showing the words only to take them back would flicker.
pub(crate) fn hide_restart(text: &str) -> &str {
    let words: Vec<&str> = text.split_whitespace().collect();
    for size in (2..=LONGEST_PHRASE).rev() {
        for restarted in (1..size).rev() {
            let Some(start) = words.len().checked_sub(size + restarted) else {
                continue;
            };
            let (phrase, restart) = words[start..].split_at(size);
            if is_unfinished(phrase) && same_words(&phrase[..restarted], restart) {
                let hidden_from = restart[0].as_ptr() as usize - text.as_ptr() as usize;
                return text[..hidden_from].trim_end();
            }
        }
    }
    text
}

/// Whether `word` was given up halfway and started again, which the model
/// writes as "stru- structure".
fn is_broken_off(word: &str, next: &str) -> bool {
    let Some(start) = word.trim_end_matches([',', '.']).strip_suffix('-') else {
        return false;
    };
    let first_letter = |word: &str| word.to_lowercase().chars().next();
    !start.is_empty() && first_letter(start) == first_letter(next)
}

/// Whether the last `size` words repeat the `size` before them out of
/// hesitation.
fn ends_with_hesitation(words: &[String], size: usize) -> bool {
    let Some(start) = words.len().checked_sub(2 * size) else {
        return false;
    };
    let (first, second) = words[start..].split_at(size);
    same_words(first, second) && is_unfinished(first)
}

fn same_words(first: &[impl AsRef<str>], second: &[impl AsRef<str>]) -> bool {
    first
        .iter()
        .zip(second)
        .all(|(a, b)| spoken(a.as_ref()) == spoken(b.as_ref()))
}

/// Whether a phrase stops where no thought can end.
fn is_unfinished(phrase: &[impl AsRef<str>]) -> bool {
    let Some(last) = phrase.last().map(AsRef::as_ref) else {
        return false;
    };
    let word = spoken(last);
    let word = word.as_str();
    ANNOUNCING.contains(&word)
        || (STARTING.contains(&word) && !closes_sentence(last))
        || (LINKING.contains(&word) && phrase.len() > 1)
}

/// A word as it sounds: no punctuation or capital letters.
fn spoken(word: &str) -> String {
    word.trim_matches(|c: char| !c.is_alphanumeric())
        .to_lowercase()
}

fn without_punctuation(word: &str) -> &str {
    word.trim_end_matches(|c: char| !c.is_alphanumeric())
}

fn punctuation(word: &str) -> &str {
    &word[without_punctuation(word).len()..]
}

/// Whether the word ends a sentence. An ellipsis does not: it is how the model
/// writes someone trailing off.
fn closes_sentence(word: &str) -> bool {
    matches!(punctuation(word), "." | "?" | "!")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removes_phrases_repeated_while_thinking() {
        for (said, meant) in [
            (
                "Eu queria entender por que o por que o por que o presidente vive num palácio.",
                "Eu queria entender por que o presidente vive num palácio.",
            ),
            (
                "Entender por que o. Por que o... Por que o presidente vive.",
                "Entender por que o presidente vive.",
            ),
            (
                "Eu quero que o, que o, que o botão fique azul e que a, que a tela abra.",
                "Eu quero que o botão fique azul e que a tela abra.",
            ),
            (
                "Eu, eu, eu preciso ver com o o time.",
                "Eu preciso ver com o time.",
            ),
            ("Eu acho que, eu acho que sim.", "Eu acho que sim."),
            (
                "I want the, I want the, I want the button to be blue.",
                "I want the button to be blue.",
            ),
            ("I need to, I need to go.", "I need to go."),
        ] {
            assert_eq!(remove_hesitation(said), meant);
        }
    }

    #[test]
    fn keeps_repetition_meant_as_such() {
        for text in [
            "Esse bolo ficou muito, muito bom.",
            "Ficou lindo, lindo, lindo.",
            "Não, não, não faz isso.",
            "No, no, no. Stop.",
            "O que que é isso?",
            "Ele para para pensar.",
            "Se se tratar de um erro, avise.",
            "Falei com ela. Ela disse que vem.",
            "Quando falei com ela, ela disse que vem.",
            "Quem ligou fui eu. Eu precisava saber.",
            "Falei com a Ana e com a Bia.",
            "Passo a passo, dia a dia.",
            "Please log in in the morning.",
            "It had had problems before.",
        ] {
            assert_eq!(remove_hesitation(text), text);
        }
    }

    #[test]
    fn removes_words_given_up_halfway() {
        assert_eq!(
            remove_hesitation("Qual a melhor estu- estu- estu- estrutura para o projeto?"),
            "Qual a melhor estrutura para o projeto?"
        );
        assert_eq!(
            remove_hesitation("Cuidados pré- e pós-operatórios."),
            "Cuidados pré- e pós-operatórios."
        );
    }

    #[test]
    fn hides_a_phrase_being_said_again() {
        assert_eq!(
            hide_restart("Eu queria entender por que o por que"),
            "Eu queria entender por que o"
        );
        assert_eq!(hide_restart("I want the, I"), "I want the,");
        assert_eq!(
            hide_restart("O botão fica azul e a"),
            "O botão fica azul e a"
        );
        assert_eq!(hide_restart(""), "");
    }
}
