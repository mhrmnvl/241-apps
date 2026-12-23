use std::sync::OnceLock;

use platform_core::error::AppError;
use regex::Regex;
use serde_json::Value;

use crate::modules::questions::content::{
    Choice, EssayContent, MultipleChoiceContent, MultipleResponseContent, QuestionContent,
    QuestionType,
};
use crate::modules::questions::validate::validate_question_content;
use crate::shared::html_sanitizer::sanitize_question_html;

static MEDIA_OR_LATEX_RE: OnceLock<Option<Regex>> = OnceLock::new();
static STRIP_HTML_RE: OnceLock<Option<Regex>> = OnceLock::new();
static HTML_TAG_RE: OnceLock<Option<Regex>> = OnceLock::new();

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreparedQuestion {
    pub body_html: String,
    pub content: QuestionContent,
}

pub fn has_html_content(html: &str) -> bool {
    let media_re = MEDIA_OR_LATEX_RE.get_or_init(|| Regex::new(r"<img\b|data-latex=").ok());
    if media_re.as_ref().is_some_and(|re| re.is_match(html)) {
        return true;
    }
    let strip_re = STRIP_HTML_RE.get_or_init(|| Regex::new(r"<[^>]*>|&nbsp;|\s").ok());
    strip_re
        .as_ref()
        .is_some_and(|re| !re.replace_all(html, "").is_empty())
}

pub const MIN_POINTS: f64 = 0.25;
pub const MAX_POINTS: f64 = 100.0;

pub fn assert_valid_points(points: f64) -> Result<(), AppError> {
    if !points.is_finite() || !(MIN_POINTS..=MAX_POINTS).contains(&points) {
        return Err(AppError::bad_request("FIELD_OUT_OF_RANGE")
            .with("field", "points")
            .with("min", 0.25)
            .with("max", 100));
    }
    Ok(())
}

pub fn to_plain_summary(html: &str, limit: usize) -> String {
    if html.is_empty() {
        return String::new();
    }
    let tag_re = HTML_TAG_RE.get_or_init(|| Regex::new(r"<[^>]*>").ok());
    let without_tags = tag_re.as_ref().map_or_else(
        || html.to_owned(),
        |re| re.replace_all(html, " ").into_owned(),
    );
    let no_nbsp = without_tags.replace("&nbsp;", " ");
    let text = no_nbsp.split_whitespace().collect::<Vec<_>>().join(" ");
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= limit {
        return text;
    }
    let boundary = chars[..limit].iter().rposition(|&c| c == ' ').unwrap_or(0);
    let cut = if boundary > 0 { boundary } else { limit };
    let mut out: String = chars[..cut].iter().collect();
    out.push('…');
    out
}

pub(crate) fn sanitize_choices(choices: Vec<Choice>) -> Result<Vec<Choice>, AppError> {
    choices
        .into_iter()
        .map(|choice| {
            let html = sanitize_question_html(&choice.html);
            if !has_html_content(&html) {
                return Err(AppError::bad_request("FIELD_REQUIRED").with("field", "choiceText"));
            }
            Ok(Choice {
                key: choice.key,
                html,
            })
        })
        .collect()
}

pub fn prepare_question(
    q_type: QuestionType,
    body_html: &str,
    content: &Value,
) -> Result<PreparedQuestion, AppError> {
    let body = sanitize_question_html(body_html);
    if !has_html_content(&body) {
        return Err(AppError::bad_request("FIELD_REQUIRED").with("field", "questionText"));
    }
    let validated = validate_question_content(q_type, content)?;
    let sanitized = match validated {
        QuestionContent::MultipleChoice(mc) => {
            QuestionContent::MultipleChoice(MultipleChoiceContent {
                choices: sanitize_choices(mc.choices)?,
                answer: mc.answer,
            })
        }
        QuestionContent::MultipleResponse(mr) => {
            QuestionContent::MultipleResponse(MultipleResponseContent {
                choices: sanitize_choices(mr.choices)?,
                answer: mr.answer,
            })
        }
        QuestionContent::Essay(essay) => {
            let guide = essay
                .guide_html
                .as_deref()
                .map(sanitize_question_html)
                .filter(|s| has_html_content(s));
            QuestionContent::Essay(EssayContent { guide_html: guide })
        }
        other => other,
    };
    Ok(PreparedQuestion {
        body_html: body,
        content: sanitized,
    })
}
