use jiff::Timestamp;
use jiff::tz::TimeZone;
use platform_core::error::AppError;
use platform_core::time::today_jakarta;

use crate::modules::categories::domain::validate_year;
use crate::modules::incoming::domain::enums::DispositionStatus;
use crate::modules::incoming::domain::inputs::{
    CreateIncomingLetterInput, UpdateDispositionInput, UpdateIncomingLetterInput,
    ValidatedCreateIncoming, ValidatedUpdateDisposition, ValidatedUpdateIncoming,
};

const MAX_ORIGIN_NUMBER_CHARS: usize = 150;
const MAX_SENDER_NAME_CHARS: usize = 200;
const MAX_SUBJECT_CHARS: usize = 300;
const MAX_ASSIGNEE_SNAPSHOT_CHARS: usize = 150;

fn require_trimmed(raw: &str, label: &str, max_len: usize) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request("FIELD_REQUIRED").with("field", label));
    }
    if trimmed.chars().count() > max_len {
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", label)
            .with("max", max_len));
    }
    Ok(trimmed.to_owned())
}

fn require_non_blank(raw: &str, label: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request("FIELD_REQUIRED").with("field", label));
    }
    Ok(trimmed.to_owned())
}

fn normalize_optional_text(raw: Option<String>) -> Option<String> {
    raw.and_then(|value| {
        let trimmed = value.trim();
        (!trimmed.is_empty()).then(|| trimmed.to_owned())
    })
}

#[must_use]
pub fn parse_positive_agenda_number(raw: &str) -> Option<i32> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || !trimmed.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    trimmed.parse::<i32>().ok().filter(|&n| n >= 1)
}

#[must_use]
pub fn resolve_completed_at(
    existing_completed_at: Option<Timestamp>,
    next_status: DispositionStatus,
    now: Timestamp,
) -> Option<Timestamp> {
    match next_status {
        DispositionStatus::Completed => existing_completed_at.or(Some(now)),
        DispositionStatus::Pending | DispositionStatus::InProgress => None,
    }
}

pub(crate) fn validate_create_incoming(
    input: CreateIncomingLetterInput,
    tz: &TimeZone,
) -> Result<ValidatedCreateIncoming, AppError> {
    let received_date = input.received_date.unwrap_or_else(|| today_jakarta(tz));
    let agenda_year = validate_year(i32::from(received_date.year()))?;
    Ok(ValidatedCreateIncoming {
        agenda_year,
        origin_letter_number: require_trimmed(
            &input.origin_letter_number,
            "originLetterNumber",
            MAX_ORIGIN_NUMBER_CHARS,
        )?,
        letter_date: input.letter_date,
        received_date,
        sender_name: require_trimmed(&input.sender_name, "sender", MAX_SENDER_NAME_CHARS)?,
        subject: require_trimmed(&input.subject, "subject", MAX_SUBJECT_CHARS)?,
        urgency: input.urgency.unwrap_or_default(),
        summary: normalize_optional_text(input.summary),
    })
}

pub(crate) fn validate_update_incoming(
    input: UpdateIncomingLetterInput,
) -> Result<ValidatedUpdateIncoming, AppError> {
    Ok(ValidatedUpdateIncoming {
        origin_letter_number: input
            .origin_letter_number
            .map(|v| require_trimmed(&v, "originLetterNumber", MAX_ORIGIN_NUMBER_CHARS))
            .transpose()?,
        letter_date: input.letter_date,
        received_date: input.received_date,
        sender_name: input
            .sender_name
            .map(|v| require_trimmed(&v, "sender", MAX_SENDER_NAME_CHARS))
            .transpose()?,
        subject: input
            .subject
            .map(|v| require_trimmed(&v, "subject", MAX_SUBJECT_CHARS))
            .transpose()?,
        urgency: input.urgency,
        summary: input.summary.normalize(),
    })
}

pub(crate) fn validate_create_disposition_instruction(raw: &str) -> Result<String, AppError> {
    require_non_blank(raw, "dispositionInstruction")
}

pub(crate) fn validate_update_disposition(
    input: UpdateDispositionInput,
) -> Result<ValidatedUpdateDisposition, AppError> {
    Ok(ValidatedUpdateDisposition {
        instruction: input
            .instruction
            .map(|v| require_non_blank(&v, "dispositionInstruction"))
            .transpose()?,
        due_date: input.due_date,
        status: input.status,
        completion_note: input.completion_note.normalize(),
    })
}

pub(crate) fn resolve_assignee_snapshot(
    upstream_name: Option<&str>,
    fallback_name: Option<&str>,
    upstream_position: Option<&str>,
    fallback_position: Option<&str>,
) -> Result<(String, Option<String>), AppError> {
    let chosen_name = upstream_name
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .or_else(|| fallback_name.map(str::trim).filter(|s| !s.is_empty()))
        .ok_or_else(|| AppError::bad_request("ASSIGNEE_NAME_REQUIRED"))?;
    let name: String = chosen_name
        .chars()
        .take(MAX_ASSIGNEE_SNAPSHOT_CHARS)
        .collect();
    let position = upstream_position
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .or_else(|| fallback_position.map(str::trim).filter(|s| !s.is_empty()))
        .map(|value| value.chars().take(MAX_ASSIGNEE_SNAPSHOT_CHARS).collect());
    Ok((name, position))
}
