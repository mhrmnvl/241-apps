use std::collections::HashSet;

use crate::modules::question_imports::domain::inline_latex::inline_to_html;
use crate::modules::question_imports::domain::validate::{is_blank, plain};
use crate::modules::question_imports::domain::vertical_lines::{
    choice_marker, strip_choice_marker, strip_question_number,
};
use crate::modules::question_imports::domain::{
    ImportRowIssue, ParseResult, ParsedQuestion, build_import_content, parse_points,
};
use crate::modules::questions::{CHOICE_KEYS, Choice, ChoiceKey, QuestionType};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum ChoiceSource {
    #[default]
    None,
    Typed,
    Automatic,
    Mixed,
}

impl ChoiceSource {
    pub(super) fn record(&mut self, automatic: bool) {
        *self = match (*self, automatic) {
            (Self::None | Self::Automatic, true) => Self::Automatic,
            (Self::None | Self::Typed, false) => Self::Typed,
            _ => Self::Mixed,
        };
    }
}

pub(super) struct Draft {
    pub(super) order: usize,
    pub(super) q_type: QuestionType,
    pub(super) body: Vec<String>,
    pub(super) choices: Vec<String>,
    pub(super) choice_source: ChoiceSource,
    pub(super) answering: bool,
    pub(super) key: String,
    pub(super) ignore_harakat: bool,
    pub(super) error: Option<String>,
}

impl Draft {
    pub(super) fn new(order: usize, q_type: QuestionType, body: Vec<String>) -> Self {
        Self {
            order,
            q_type,
            body,
            choices: Vec::new(),
            choice_source: ChoiceSource::None,
            answering: false,
            key: String::new(),
            ignore_harakat: false,
            error: None,
        }
    }
}

pub(super) const fn section_name(q_type: QuestionType) -> &'static str {
    match q_type {
        QuestionType::MultipleChoice => "PG",
        QuestionType::MultipleResponse => "PG Kompleks",
        QuestionType::TrueFalse => "Benar/Salah",
        QuestionType::ShortAnswer => "Isian",
        QuestionType::Essay => "Uraian",
    }
}

pub(super) const fn has_choices(q_type: QuestionType) -> bool {
    matches!(
        q_type,
        QuestionType::MultipleChoice | QuestionType::MultipleResponse
    )
}

fn check_typed_order(choices: &[String]) -> Result<(), String> {
    let mut end = choices.len();
    while end > 0 && is_blank(&strip_choice_marker(&choices[end - 1])) {
        end -= 1;
    }
    for (idx, choice) in choices[..end].iter().enumerate() {
        let Some(&expected) = CHOICE_KEYS.get(idx) else {
            return Ok(());
        };
        if is_blank(&strip_choice_marker(choice))
            || choice_marker(&plain(choice)).map(|(k, _)| k) != Some(expected)
        {
            return Err(format!(
                "Pilihan harus berurutan A, B, C dan seterusnya, pilihan {expected:?} kosong atau tidak berurutan"
            ));
        }
    }
    Ok(())
}

fn resolve_choice_key(
    q_type: QuestionType,
    choices: &[Choice],
    raw_key: &str,
) -> Result<String, String> {
    let available: HashSet<String> = choices.iter().map(|c| format!("{:?}", c.key)).collect();
    let letters: Vec<String> = raw_key
        .split(|c: char| c.is_whitespace() || c == ',' || c == ';')
        .filter(|part| !part.is_empty())
        .map(|part| part.trim_end_matches(['.', ')']).to_ascii_uppercase())
        .collect();
    for letter in &letters {
        if !available.contains(letter.as_str()) {
            return Err(format!(
                "Kunci {letter} tidak ada di antara pilihan soal ini"
            ));
        }
    }
    if q_type == QuestionType::MultipleChoice && letters.len() != 1 {
        return Err(
            "PG hanya boleh satu Kunci; gunakan BAGIAN PG KOMPLEKS untuk lebih dari satu jawaban"
                .to_owned(),
        );
    }
    Ok(letters.join(", "))
}

fn validate_points_line(points: Option<&str>, cut: bool) -> Result<&str, String> {
    match points {
        None if cut => Err(
            "soal tidak diakhiri baris Poin (baris yang diawali angka dibaca sebagai soal baru; tulis pernyataan sebagai (1), (2))"
                .to_owned(),
        ),
        None => Err("soal tidak diakhiri baris Poin".to_owned()),
        Some("") => Err("Poin belum diisi (hapus slot soal yang tidak dipakai)".to_owned()),
        Some(raw) => Ok(raw),
    }
}

fn build_draft_question(
    draft: &Draft,
    points: Option<&str>,
    cut: bool,
) -> Result<ParsedQuestion, String> {
    if let Some(ref err) = draft.error {
        return Err(err.clone());
    }
    let pts = validate_points_line(points, cut)?;
    if draft.choice_source == ChoiceSource::Mixed {
        return Err("pilihan tidak boleh mencampur ketikan dan penomoran otomatis".to_owned());
    }
    let body_html = inline_to_html(&strip_question_number(&draft.body.join("<br>")));
    if is_blank(&body_html) {
        return Err("soal kosong".to_owned());
    }
    if draft.choice_source == ChoiceSource::Typed {
        check_typed_order(&draft.choices)?;
    }
    let filled: Vec<&String> = draft
        .choices
        .iter()
        .filter(|c| !is_blank(&strip_choice_marker(c)))
        .collect();
    if has_choices(draft.q_type) && !(2..=CHOICE_KEYS.len()).contains(&filled.len()) {
        return Err("Pilihan jawaban harus 2 sampai 5".to_owned());
    }
    if draft.q_type != QuestionType::Essay && draft.key.trim().is_empty() {
        return Err("Kunci jawaban harus diisi".to_owned());
    }
    let choices: Vec<Choice> = filled
        .iter()
        .enumerate()
        .map(|(idx, choice)| Choice {
            key: CHOICE_KEYS.get(idx).copied().unwrap_or(ChoiceKey::E),
            html: inline_to_html(&strip_choice_marker(choice)),
        })
        .collect();
    let key = if has_choices(draft.q_type) {
        resolve_choice_key(draft.q_type, &choices, &draft.key)?
    } else {
        draft.key.clone()
    };
    Ok(ParsedQuestion {
        row: draft.order,
        question_type: draft.q_type,
        body_html,
        content: build_import_content(draft.q_type, &choices, &key, draft.ignore_harakat)?,
        points: parse_points(pts)?,
    })
}

pub(super) fn finish_draft(
    result: &mut ParseResult,
    draft: &Draft,
    points: Option<&str>,
    cut: bool,
) {
    match build_draft_question(draft, points, cut) {
        Ok(question) => result.questions.push(question),
        Err(msg) => result.errors.push(ImportRowIssue {
            row: draft.order,
            reason: format!(
                "Bagian {}, soal {}: {msg}",
                section_name(draft.q_type),
                draft.order
            ),
        }),
    }
}
