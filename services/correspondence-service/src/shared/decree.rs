use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

const DECREE_INVALID_CODE: &str = "DECREE_SECTIONS_INVALID";
const MAX_HEADER_TITLE_CHARS: usize = 255;
const MAX_ABOUT_TITLE_CHARS: usize = 500;
const MAX_CLAUSE_CHARS: usize = 2_000;
const MAX_ORDINAL_CHARS: usize = 60;
const MAX_DECISION_CONTENT_CHARS: usize = 4_000;
const MAX_COPY_CHARS: usize = 300;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct DecreeDecision {
    pub ordinal: String,
    pub content: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct DecreeSections {
    pub header_title: String,
    pub about_title: String,
    #[serde(default)]
    pub considering: Vec<String>,
    #[serde(default)]
    pub recalling: Vec<String>,
    #[serde(default)]
    pub noticing: Vec<String>,
    pub decisions: Vec<DecreeDecision>,
    #[serde(default)]
    pub copies: Vec<String>,
}

fn validate_trimmed_text(raw: &str, field: &str, max_chars: usize) -> Result<String, AppError> {
    let trimmed = raw.trim();
    let len = trimmed.chars().count();
    if len == 0 {
        return Err(AppError::bad_request("FIELD_REQUIRED").with("field", &field));
    }
    if len > max_chars {
        return Err(AppError::bad_request("FIELD_TOO_LONG").with("field", &field).with("max", &max_chars));
    }
    Ok(trimmed.to_owned())
}

fn validate_text_list(
    items: &[String],
    field: &str,
    max_chars: usize,
) -> Result<Vec<String>, AppError> {
    items
        .iter()
        .map(|item| validate_trimmed_text(item, field, max_chars))
        .collect()
}

fn validate_decision(item: &DecreeDecision) -> Result<DecreeDecision, AppError> {
    Ok(DecreeDecision {
        ordinal: validate_trimmed_text(&item.ordinal, "decreeOrdinal", MAX_ORDINAL_CHARS)?,
        content: validate_trimmed_text(&item.content, "decreeDecision", MAX_DECISION_CONTENT_CHARS)?,
    })
}

pub fn validate_decree_sections(input: &DecreeSections) -> Result<DecreeSections, AppError> {
    let header_title = validate_trimmed_text(
        &input.header_title,
        "decreeHeader",
        MAX_HEADER_TITLE_CHARS,
    )?;
    let about_title =
        validate_trimmed_text(&input.about_title, "decreeAbout", MAX_ABOUT_TITLE_CHARS)?;
    let considering = validate_text_list(&input.considering, "considering", MAX_CLAUSE_CHARS)?;
    let recalling = validate_text_list(&input.recalling, "recalling", MAX_CLAUSE_CHARS)?;
    let noticing = validate_text_list(&input.noticing, "noticing", MAX_CLAUSE_CHARS)?;
    if input.decisions.is_empty() {
        return Err(AppError::bad_request("DECREE_DECISION_REQUIRED"));
    }
    let decisions = input
        .decisions
        .iter()
        .map(validate_decision)
        .collect::<Result<Vec<_>, _>>()?;
    let copies = validate_text_list(&input.copies, "copies", MAX_COPY_CHARS)?;
    Ok(DecreeSections {
        header_title,
        about_title,
        considering,
        recalling,
        noticing,
        decisions,
        copies,
    })
}

pub fn parse_optional_decree_sections(
    val: Option<serde_json::Value>,
) -> Result<Option<DecreeSections>, AppError> {
    match val {
        None | Some(serde_json::Value::Null) => Ok(None),
        Some(other) => serde_json::from_value(other)
            .map(Some)
            .map_err(|err| AppError::internal(format!("stored decree structure is invalid: {err}"))),
    }
}
