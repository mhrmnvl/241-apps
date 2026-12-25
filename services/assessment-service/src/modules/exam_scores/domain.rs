use jiff::Timestamp;
use platform_core::error::AppError;
use platform_core::gender::UserGender;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

const MAX_STUDENT_NAME_CHARS: usize = 200;
const MAX_STUDENT_NIS_CHARS: usize = 50;
const MAX_EXAM_TITLE_CHARS: usize = 200;
const MAX_EVENT_NAME_CHARS: usize = 150;
const MAX_EXAM_TYPE_CHARS: usize = 20;

#[derive(Debug, Clone)]
pub(crate) struct ReceiveExamScoreInput {
    pub exam_session_id: Uuid,
    pub enrollment_id: Uuid,
    pub student_id: Uuid,
    pub student_name: Option<String>,
    pub student_nis: Option<String>,
    pub subject_id: Uuid,
    pub grade_id: Uuid,
    pub classroom_id: Uuid,
    pub semester_id: Uuid,
    pub exam_title: String,
    pub event_id: Option<Uuid>,
    pub event_name: Option<String>,
    pub exam_type: Option<String>,
    pub raw_score: f64,
    pub max_score: f64,
    pub score: f64,
    pub graded_at: Timestamp,
}

#[derive(Debug, Clone)]
pub(crate) struct ValidatedExamScore {
    pub exam_session_id: Uuid,
    pub enrollment_id: Uuid,
    pub student_id: Uuid,
    pub student_name: Option<String>,
    pub student_nis: Option<String>,
    pub subject_id: Uuid,
    pub grade_id: Uuid,
    pub classroom_id: Uuid,
    pub semester_id: Uuid,
    pub exam_title: String,
    pub event_id: Option<Uuid>,
    pub event_name: Option<String>,
    pub exam_type: Option<String>,
    pub raw_score: f64,
    pub max_score: f64,
    pub score: f64,
    pub graded_at: Timestamp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ExamScoreReceiptDto {
    pub id: Uuid,
    pub exam_session_id: Uuid,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ExamScoreDto {
    pub id: Uuid,
    pub exam_session_id: Uuid,
    pub enrollment_id: Uuid,
    pub student_id: Uuid,
    pub student_name: Option<String>,
    pub student_nis: Option<String>,
    #[schema(value_type = Option<UserGender>)]
    pub student_gender: Option<String>,
    pub grade_id: Uuid,
    pub subject_id: Uuid,
    pub classroom_id: Uuid,
    pub classroom_name: Option<String>,
    pub semester_id: Uuid,
    pub exam_title: String,
    pub event_id: Option<Uuid>,
    pub event_name: Option<String>,
    pub exam_type: Option<String>,
    pub raw_score: f64,
    pub max_score: f64,
    pub score: f64,
    pub graded_at: Timestamp,
}

fn check_optional_len(value: Option<&str>, max: usize, field: &str) -> Result<(), AppError> {
    if let Some(text) = value
        && text.chars().count() > max
    {
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", field)
            .with("max", max));
    }
    Ok(())
}

fn validate_numbers(raw_score: f64, max_score: f64, score: f64) -> Result<(), AppError> {
    if !raw_score.is_finite() || raw_score < 0.0 {
        return Err(AppError::bad_request("FIELD_NEGATIVE").with("field", "rawScore"));
    }
    if !max_score.is_finite() || max_score < 0.0 {
        return Err(AppError::bad_request("FIELD_NEGATIVE").with("field", "maxScore"));
    }
    if !score.is_finite() || !(0.0..=100.0).contains(&score) {
        return Err(AppError::bad_request("FIELD_OUT_OF_RANGE")
            .with("field", "examScore")
            .with("min", 0)
            .with("max", 100));
    }
    Ok(())
}

pub(crate) fn validate_receive_exam_score(
    input: ReceiveExamScoreInput,
) -> Result<ValidatedExamScore, AppError> {
    validate_numbers(input.raw_score, input.max_score, input.score)?;
    if input.exam_title.trim().is_empty() || input.exam_title.chars().count() > MAX_EXAM_TITLE_CHARS
    {
        return Err(AppError::bad_request("FIELD_LENGTH_OUT_OF_RANGE")
            .with("field", "examTitle")
            .with("min", 1)
            .with("max", 200));
    }
    check_optional_len(
        input.student_name.as_deref(),
        MAX_STUDENT_NAME_CHARS,
        "studentName",
    )?;
    check_optional_len(
        input.student_nis.as_deref(),
        MAX_STUDENT_NIS_CHARS,
        "studentNumber",
    )?;
    check_optional_len(
        input.event_name.as_deref(),
        MAX_EVENT_NAME_CHARS,
        "examEventName",
    )?;
    check_optional_len(input.exam_type.as_deref(), MAX_EXAM_TYPE_CHARS, "examType")?;
    Ok(ValidatedExamScore {
        exam_session_id: input.exam_session_id,
        enrollment_id: input.enrollment_id,
        student_id: input.student_id,
        student_name: input.student_name,
        student_nis: input.student_nis,
        subject_id: input.subject_id,
        grade_id: input.grade_id,
        classroom_id: input.classroom_id,
        semester_id: input.semester_id,
        exam_title: input.exam_title,
        event_id: input.event_id,
        event_name: input.event_name,
        exam_type: input.exam_type,
        raw_score: input.raw_score,
        max_score: input.max_score,
        score: input.score,
        graded_at: input.graded_at,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_input() -> ReceiveExamScoreInput {
        ReceiveExamScoreInput {
            exam_session_id: Uuid::new_v4(),
            enrollment_id: Uuid::new_v4(),
            student_id: Uuid::new_v4(),
            student_name: Some("Ahmad".to_owned()),
            student_nis: Some("241001".to_owned()),
            subject_id: Uuid::new_v4(),
            grade_id: Uuid::new_v4(),
            classroom_id: Uuid::new_v4(),
            semester_id: Uuid::new_v4(),
            exam_title: "ASAS Matematika".to_owned(),
            event_id: None,
            event_name: None,
            exam_type: Some("FINAL".to_owned()),
            raw_score: 0.0,
            max_score: 0.0,
            score: 0.0,
            graded_at: Timestamp::now(),
        }
    }

    #[test]
    fn accepts_boundary_scores_and_rejects_out_of_range() {
        assert!(validate_receive_exam_score(sample_input()).is_ok());

        let mut max_ok = sample_input();
        max_ok.score = 100.0;
        max_ok.raw_score = 50.0;
        max_ok.max_score = 50.0;
        assert!(validate_receive_exam_score(max_ok).is_ok());

        for bad_score in [-0.01, 100.01, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let mut bad = sample_input();
            bad.score = bad_score;
            assert!(validate_receive_exam_score(bad).is_err());
        }

        let mut neg_raw = sample_input();
        neg_raw.raw_score = -1.0;
        assert!(validate_receive_exam_score(neg_raw).is_err());

        let mut neg_max = sample_input();
        neg_max.max_score = -1.0;
        assert!(validate_receive_exam_score(neg_max).is_err());
    }

    #[test]
    fn rejects_empty_title_and_overlength_strings() {
        let mut blank_title = sample_input();
        blank_title.exam_title = "   ".to_owned();
        assert!(validate_receive_exam_score(blank_title).is_err());

        let mut long_title = sample_input();
        long_title.exam_title = "x".repeat(201);
        assert!(validate_receive_exam_score(long_title).is_err());

        let mut long_name = sample_input();
        long_name.student_name = Some("x".repeat(201));
        assert!(validate_receive_exam_score(long_name).is_err());

        let mut long_nis = sample_input();
        long_nis.student_nis = Some("x".repeat(51));
        assert!(validate_receive_exam_score(long_nis).is_err());

        let mut long_event = sample_input();
        long_event.event_name = Some("x".repeat(151));
        assert!(validate_receive_exam_score(long_event).is_err());

        let mut long_type = sample_input();
        long_type.exam_type = Some("x".repeat(21));
        assert!(validate_receive_exam_score(long_type).is_err());
    }
}
