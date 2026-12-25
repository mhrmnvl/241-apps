use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ExamScorePayload {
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

pub fn scale_score(raw_score: f64, max_score: f64) -> f64 {
    if max_score > 0.0 {
        (((raw_score / max_score) * 1e10).round() / 1e6 + 0.5).floor() / 100.0
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scales_scores_with_two_decimal_rounding_and_zero_guard() {
        assert!((scale_score(85.0, 100.0) - 85.0).abs() < f64::EPSILON);
        assert!((scale_score(2.0, 3.0) - 66.67).abs() < f64::EPSILON);
        assert!((scale_score(1.0, 3.0) - 33.33).abs() < f64::EPSILON);
        assert!((scale_score(10.0, 0.0) - 0.0).abs() < f64::EPSILON);
        assert!((scale_score(10.0, -5.0) - 0.0).abs() < f64::EPSILON);
    }

    #[test]
    fn scaled_scores_equal_the_exact_fraction() {
        for max_score in [8_u32, 25, 30, 32, 40, 45, 60, 80, 100, 200] {
            for hundredths in 0..=max_score * 100 {
                let exact = (hundredths * 200 + max_score) / (max_score * 2);
                let scaled = scale_score(f64::from(hundredths) / 100.0, f64::from(max_score));
                assert!(
                    (scaled - f64::from(exact) / 100.0).abs() < 1e-9,
                    "{hundredths} hundredths of {max_score} gave {scaled}"
                );
            }
        }
    }

    #[test]
    fn serializes_all_17_camelcase_fields() -> Result<(), serde_json::Error> {
        let payload = ExamScorePayload {
            exam_session_id: Uuid::nil(),
            enrollment_id: Uuid::nil(),
            student_id: Uuid::nil(),
            student_name: Some("Ahmad".to_owned()),
            student_nis: Some("241001".to_owned()),
            subject_id: Uuid::nil(),
            grade_id: Uuid::nil(),
            classroom_id: Uuid::nil(),
            semester_id: Uuid::nil(),
            exam_title: "UTS Matematika".to_owned(),
            event_id: None,
            event_name: None,
            exam_type: Some("MIDTERM".to_owned()),
            raw_score: 40.0,
            max_score: 50.0,
            score: 80.0,
            graded_at: Timestamp::UNIX_EPOCH,
        };
        let value = serde_json::to_value(&payload)?;
        let obj = value.as_object();
        assert_eq!(obj.map(serde_json::Map::len), Some(17));
        assert_eq!(value["examTitle"], "UTS Matematika");
        assert_eq!(value["rawScore"], 40.0);
        assert_eq!(value["maxScore"], 50.0);
        assert_eq!(value["score"], 80.0);
        Ok(())
    }
}
