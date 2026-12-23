use std::collections::HashSet;

use platform_core::error::Refusal;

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
    pub(super) error: Option<Refusal>,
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

pub(super) const fn has_choices(q_type: QuestionType) -> bool {
    matches!(
        q_type,
        QuestionType::MultipleChoice | QuestionType::MultipleResponse
    )
}

fn check_typed_order(choices: &[String]) -> Result<(), Refusal> {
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
            return Err(Refusal::new("CHOICES_OUT_OF_ORDER").with("choiceKey", expected));
        }
    }
    Ok(())
}

fn resolve_choice_key(
    q_type: QuestionType,
    choices: &[Choice],
    raw_key: &str,
) -> Result<String, Refusal> {
    let available: HashSet<String> = choices.iter().map(|c| format!("{:?}", c.key)).collect();
    let letters: Vec<String> = raw_key
        .split(|c: char| c.is_whitespace() || c == ',' || c == ';')
        .filter(|part| !part.is_empty())
        .map(|part| part.trim_end_matches(['.', ')']).to_ascii_uppercase())
        .collect();
    for letter in &letters {
        if !available.contains(letter.as_str()) {
            return Err(Refusal::new("KEY_NOT_AMONG_CHOICES").with("choiceKey", letter));
        }
    }
    if q_type == QuestionType::MultipleChoice && letters.len() != 1 {
        return Err(Refusal::new("ONE_KEY_PER_MULTIPLE_CHOICE"));
    }
    Ok(letters.join(", "))
}

fn validate_points_line(points: Option<&str>, cut: bool) -> Result<&str, Refusal> {
    match points {
        None if cut => Err(Refusal::new("NUMBERED_LINE_SPLIT_QUESTION")),
        None => Err(Refusal::new("POINTS_LINE_MISSING")),
        Some("") => Err(Refusal::new("POINTS_EMPTY")),
        Some(raw) => Ok(raw),
    }
}

fn build_draft_question(
    draft: &Draft,
    points: Option<&str>,
    cut: bool,
) -> Result<ParsedQuestion, Refusal> {
    if let Some(ref err) = draft.error {
        return Err(err.clone());
    }
    let pts = validate_points_line(points, cut)?;
    if draft.choice_source == ChoiceSource::Mixed {
        return Err(Refusal::new("MIXED_CHOICE_NUMBERING"));
    }
    let body_html = inline_to_html(&strip_question_number(&draft.body.join("<br>")));
    if is_blank(&body_html) {
        return Err(Refusal::new("QUESTION_EMPTY"));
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
        return Err(Refusal::new("CHOICE_COUNT_OUT_OF_RANGE")
            .with("min", 2)
            .with("max", CHOICE_KEYS.len()));
    }
    if draft.q_type != QuestionType::Essay && draft.key.trim().is_empty() {
        return Err(Refusal::new("FIELD_REQUIRED").with("field", "answerKey"));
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
        Err(problem) => result.errors.push(ImportRowIssue {
            row: draft.order,
            refusal: Refusal::new("SECTION_QUESTION_INVALID")
                .with("importSection", draft.q_type)
                .with("questionNumber", draft.order)
                .with("problem", problem),
        }),
    }
}
