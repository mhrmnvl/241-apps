use std::sync::OnceLock;

use regex::Regex;

use crate::modules::questions::{ChoiceKey, QuestionType};

static TRAILING_PAREN_RE: OnceLock<Option<Regex>> = OnceLock::new();
static SLASH_SPACES_RE: OnceLock<Option<Regex>> = OnceLock::new();
static LABEL_RE: OnceLock<Option<Regex>> = OnceLock::new();
static CHOICE_LINE_RE: OnceLock<Option<Regex>> = OnceLock::new();
static QUESTION_NUM_RE: OnceLock<Option<Regex>> = OnceLock::new();
static CHOICE_MARKER_RE: OnceLock<Option<Regex>> = OnceLock::new();

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum VerticalLabel {
    AnswerKey,
    IgnoreHarakat,
    Points,
}

pub(crate) fn section_type(line: &str) -> Option<QuestionType> {
    let paren_re = TRAILING_PAREN_RE.get_or_init(|| Regex::new(r"\(\s*[^)]*\)\s*$").ok());
    let slash_re = SLASH_SPACES_RE.get_or_init(|| Regex::new(r"\s*/\s*").ok());
    let no_paren = paren_re
        .as_ref()
        .map_or(line.to_owned(), |re| re.replace(line, "").into_owned());
    let norm_slash = slash_re.as_ref().map_or(no_paren.clone(), |re| {
        re.replace_all(&no_paren, "/").into_owned()
    });
    let name = norm_slash
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_uppercase();
    match name.as_str() {
        "BAGIAN PG" => Some(QuestionType::MultipleChoice),
        "BAGIAN PG KOMPLEKS" => Some(QuestionType::MultipleResponse),
        "BAGIAN BENAR/SALAH" => Some(QuestionType::TrueFalse),
        "BAGIAN ISIAN" => Some(QuestionType::ShortAnswer),
        "BAGIAN URAIAN" => Some(QuestionType::Essay),
        _ => None,
    }
}

pub(crate) fn read_label(line: &str) -> Option<(VerticalLabel, String)> {
    let re = LABEL_RE
        .get_or_init(|| Regex::new(r"(?i)^\s*(kunci|abaikan harakat|poin)\s*:\s*(.*?)\s*$").ok());
    let caps = re.as_ref()?.captures(line)?;
    let label = match caps.get(1)?.as_str().to_lowercase().as_str() {
        "kunci" => VerticalLabel::AnswerKey,
        "abaikan harakat" => VerticalLabel::IgnoreHarakat,
        "poin" => VerticalLabel::Points,
        _ => return None,
    };
    let value = caps.get(2)?.as_str().to_owned();
    Some((label, value))
}

pub(crate) fn choice_marker(line: &str) -> Option<(ChoiceKey, String)> {
    let re = CHOICE_LINE_RE.get_or_init(|| Regex::new(r"(?s)^\s*([A-Ea-e])[.):]\s*(.*)$").ok());
    let caps = re.as_ref()?.captures(line)?;
    let key = ChoiceKey::parse_key(&caps.get(1)?.as_str().to_ascii_uppercase())?;
    let rest = caps.get(2)?.as_str().to_owned();
    Some((key, rest))
}

pub(crate) fn strip_question_number(html: &str) -> String {
    let re = QUESTION_NUM_RE
        .get_or_init(|| Regex::new(r"^((?:<[^>]+>\s*)*)\d+[.)]((?:</[^>]+>)*)\s+").ok());
    re.as_ref()
        .map_or_else(|| html.to_owned(), |r| r.replace(html, "$1$2").into_owned())
}

pub(crate) fn strip_choice_marker(html: &str) -> String {
    let re = CHOICE_MARKER_RE
        .get_or_init(|| Regex::new(r"^((?:<[^>]+>\s*)*)[A-Ea-e][.):]((?:</[^>]+>)*)\s*").ok());
    re.as_ref()
        .map_or_else(|| html.to_owned(), |r| r.replace(html, "$1$2").into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_vertical_section_headers_and_labels() {
        assert_eq!(
            section_type("BAGIAN PG"),
            Some(QuestionType::MultipleChoice)
        );
        assert_eq!(
            section_type("BAGIAN PG KOMPLEKS"),
            Some(QuestionType::MultipleResponse)
        );
        assert_eq!(
            section_type("Bagian Benar / Salah"),
            Some(QuestionType::TrueFalse)
        );
        assert_eq!(
            section_type("BAGIAN PG (20 soal)"),
            Some(QuestionType::MultipleChoice)
        );
        assert_eq!(
            section_type("BAGIAN ISIAN"),
            Some(QuestionType::ShortAnswer)
        );
        assert_eq!(section_type("BAGIAN URAIAN"), Some(QuestionType::Essay));
        assert_eq!(section_type("Bagian lain"), None);
        assert_eq!(
            read_label("Kunci:A"),
            Some((VerticalLabel::AnswerKey, "A".to_owned()))
        );
        assert_eq!(
            read_label("Abaikan harakat: ya"),
            Some((VerticalLabel::IgnoreHarakat, "ya".to_owned()))
        );
        assert_eq!(
            read_label("poin : 1,5"),
            Some((VerticalLabel::Points, "1,5".to_owned()))
        );
        assert_eq!(read_label("Jawaban: A"), None);
    }

    #[test]
    fn parses_choice_markers_and_strips_prefixes() {
        assert_eq!(
            choice_marker("a. Merah"),
            Some((ChoiceKey::A, "Merah".to_owned()))
        );
        assert_eq!(
            choice_marker("B) Biru"),
            Some((ChoiceKey::B, "Biru".to_owned()))
        );
        assert_eq!(
            choice_marker("C: Hijau"),
            Some((ChoiceKey::C, "Hijau".to_owned()))
        );
        assert_eq!(choice_marker("E."), Some((ChoiceKey::E, String::new())));
        assert_eq!(choice_marker("F. Kuning"), None);
        assert_eq!(
            strip_question_number("<strong>1.</strong> Soal"),
            "<strong></strong>Soal"
        );
        assert_eq!(strip_question_number("3. Berapa"), "Berapa");
        assert_eq!(strip_question_number("2,5 liter"), "2,5 liter");
        assert_eq!(strip_question_number("2.5 liter"), "2.5 liter");
        assert_eq!(strip_choice_marker("A. $x$"), "$x$");
        assert_eq!(strip_choice_marker("<em>B.</em> Biru"), "<em></em>Biru");
    }
}
