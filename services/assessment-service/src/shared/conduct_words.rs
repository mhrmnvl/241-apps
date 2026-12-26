use crate::shared::report_card_types::{PrintedExtracurricularDto, PrintedPersonalityDto};
use crate::shared::types::{PredicateLetter, PredicateWord};

const DEFAULT_WORDS: [(PredicateLetter, &str); 4] = [
    (PredicateLetter::A, "Sangat baik"),
    (PredicateLetter::B, "Baik"),
    (PredicateLetter::C, "Cukup"),
    (PredicateLetter::D, "Perlu bimbingan"),
];

pub(crate) fn default_conduct_words() -> Vec<PredicateWord> {
    DEFAULT_WORDS
        .map(|(letter, label)| PredicateWord {
            letter,
            label: label.to_owned(),
        })
        .to_vec()
}

pub(crate) fn word_of(letter: Option<PredicateLetter>, words: &[PredicateWord]) -> Option<String> {
    let letter = letter?;
    words
        .iter()
        .find(|item| item.letter == letter)
        .map(|item| item.label.clone())
}

pub(crate) fn fill_missing_words(
    personality: &mut [PrintedPersonalityDto],
    extracurriculars: &mut [PrintedExtracurricularDto],
) {
    let words = default_conduct_words();
    for item in personality.iter_mut().filter(|item| item.word.is_none()) {
        item.word = word_of(item.letter, &words);
    }
    for item in extracurriculars
        .iter_mut()
        .filter(|item| item.word.is_none())
    {
        let letter = item
            .predicate
            .as_deref()
            .and_then(|raw| PredicateLetter::from_db(raw).ok());
        item.word = word_of(letter, &words);
    }
}
