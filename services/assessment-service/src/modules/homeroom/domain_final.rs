use std::collections::HashSet;

use platform_core::error::AppError;
use uuid::Uuid;

use super::dtos_final::ManualScoreInput;
use crate::shared::grading::{
    ReportCardScoreRow, SubjectGradeInput, calculate_subject_score, round2,
};
use crate::shared::submission_rows::ScoreSubmissionRecord;
use crate::shared::unsent_scores::has_unsent_scores;

pub(crate) const MANUAL_SCORE_ITEM_NAME: &str = "Nilai Akhir Manual";
const MAX_MANUAL_SCORES: usize = 200;

pub(crate) fn validate_manual_scores(scores: &[ManualScoreInput]) -> Result<(), AppError> {
    if scores.len() > MAX_MANUAL_SCORES {
        return Err(AppError::bad_request("TOO_MANY_ROWS").with("max", 200));
    }
    for entry in scores {
        if let Some(score) = entry.score.value()
            && (!score.is_finite() || !(0.0..=100.0).contains(score))
        {
            return Err(AppError::bad_request("FIELD_OUT_OF_RANGE")
                .with("field", "manualScore")
                .with("min", 0)
                .with("max", 100));
        }
    }
    Ok(())
}

pub(crate) fn calculated_of(input: &SubjectGradeInput) -> Option<f64> {
    let mut plain = input.clone();
    plain.manual_score = None;
    calculate_subject_score(&plain).map(round2)
}

pub(crate) fn has_unsent_changes(
    live: &[ReportCardScoreRow],
    submission: Option<&ScoreSubmissionRecord>,
    listed: &HashSet<Uuid>,
) -> bool {
    has_unsent_scores(live, submission, listed)
}

#[cfg(test)]
mod tests {
    use platform_core::patch::PatchField;

    use super::*;

    #[test]
    fn manual_scores_validation_enforces_range() {
        let id = Uuid::new_v4();
        assert!(
            validate_manual_scores(&[ManualScoreInput {
                enrollment_id: id,
                score: PatchField::Set(100.0),
            }])
            .is_ok()
        );
        assert!(
            validate_manual_scores(&[ManualScoreInput {
                enrollment_id: id,
                score: PatchField::Set(100.5),
            }])
            .is_err()
        );
        assert!(
            validate_manual_scores(&[ManualScoreInput {
                enrollment_id: id,
                score: PatchField::Set(-1.0),
            }])
            .is_err()
        );
    }
}
