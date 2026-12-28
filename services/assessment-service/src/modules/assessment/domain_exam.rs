use service_kit::error::AppError;
use uuid::Uuid;

use crate::shared::exam_sync::{report_card_item_name_of, report_card_item_type_of};
use crate::shared::types::AssessmentType;

const MAX_ITEM_NAME_CHARS: usize = 100;
const MAX_EXAM_TITLE_CHARS: usize = 200;
const MAX_EVENT_NAME_CHARS: usize = 150;
const MAX_ADJUSTMENT_ROWS: usize = 200;

#[derive(Debug, Clone)]
pub(crate) struct ValidatedAdjustmentScope {
    pub classroom_id: Uuid,
    pub subject_id: Uuid,
    pub semester_id: Uuid,
    pub exam_title: String,
    pub event_name: Option<String>,
    pub exam_type: Option<String>,
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "validated item name retained for tests")
    )]
    pub item_name: String,
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "validated item type retained for tests")
    )]
    pub item_type: AssessmentType,
}

pub(crate) fn validate_exam_title(raw: &str) -> Result<(String, String), AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request("EXAM_TITLES_REQUIRED"));
    }
    if trimmed.chars().count() > MAX_EXAM_TITLE_CHARS {
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", "examTitle")
            .with("max", 200));
    }
    let item_name: String = trimmed.chars().take(MAX_ITEM_NAME_CHARS).collect();
    Ok((trimmed.to_owned(), item_name))
}

pub(crate) fn validate_adjustment_scope(
    classroom_id: Uuid,
    subject_id: Uuid,
    semester_id: Uuid,
    exam_title: &str,
    event_name: Option<&str>,
    exam_type: Option<&str>,
) -> Result<ValidatedAdjustmentScope, AppError> {
    let title = exam_title.trim();
    if title.is_empty() || title.chars().count() > MAX_EXAM_TITLE_CHARS {
        return Err(AppError::bad_request("FIELD_LENGTH_OUT_OF_RANGE")
            .with("field", "examTitle")
            .with("min", 1)
            .with("max", 200));
    }
    let clean_event = event_name.map(str::trim).filter(|s| !s.is_empty());
    if let Some(ev) = clean_event
        && ev.chars().count() > MAX_EVENT_NAME_CHARS
    {
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", "examEventName")
            .with("max", 150));
    }
    let item_type = match exam_type {
        None | Some("FINAL") => AssessmentType::Final,
        Some("MIDTERM") => AssessmentType::Midterm,
        Some(_) => return Err(AppError::bad_request("INVALID_EXAM_TYPE")),
    };
    let item_name = report_card_item_name_of(clean_event, title);
    Ok(ValidatedAdjustmentScope {
        classroom_id,
        subject_id,
        semester_id,
        exam_title: title.to_owned(),
        event_name: clean_event.map(str::to_owned),
        exam_type: exam_type.map(str::to_owned),
        item_name,
        item_type,
    })
}

pub(crate) fn validate_adjustment_scores(scores: &[(Uuid, Option<f64>)]) -> Result<(), AppError> {
    if scores.len() > MAX_ADJUSTMENT_ROWS {
        return Err(AppError::bad_request("TOO_MANY_STUDENTS").with("max", 200));
    }
    for (_, val) in scores {
        super::domain::assert_score_in_range(*val, 100.0)?;
    }
    Ok(())
}

pub(crate) fn choose_exam_import_type(exam_types: &[Option<&str>]) -> AssessmentType {
    if exam_types.contains(&Some("MIDTERM")) {
        AssessmentType::Midterm
    } else {
        report_card_item_type_of(exam_types.iter().copied().flatten().next())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adjustment_scope_strips_makeup_suffix_and_respects_exam_type() {
        let scope = validate_adjustment_scope(
            Uuid::new_v4(),
            Uuid::new_v4(),
            Uuid::new_v4(),
            "ASAS Matematika (Susulan)",
            None,
            Some("MIDTERM"),
        );
        assert!(matches!(
            scope,
            Ok(s) if s.item_name == "ASAS Matematika" && s.item_type == AssessmentType::Midterm
        ));
    }

    #[test]
    fn exam_import_type_picks_midterm_when_present() {
        assert_eq!(
            choose_exam_import_type(&[Some("FINAL"), Some("MIDTERM")]),
            AssessmentType::Midterm
        );
        assert_eq!(
            choose_exam_import_type(&[None, Some("FINAL")]),
            AssessmentType::Final
        );
        assert_eq!(
            choose_exam_import_type(&[None, Some("DAILY")]),
            AssessmentType::Daily
        );
    }
}
