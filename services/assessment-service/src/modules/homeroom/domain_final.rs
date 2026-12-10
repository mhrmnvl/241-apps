use std::collections::HashSet;

use platform_core::error::AppError;
use uuid::Uuid;

use super::dtos_final::ManualScoreInput;
use crate::shared::grading::{
    ReportCardScoreRow, SubjectGradeInput, calculate_subject_score, round2,
};
use crate::shared::submission_rows::{ScoreSubmissionRecord, SubmittedScoreRow, to_submitted_rows};

pub(crate) const MANUAL_SCORE_ITEM_NAME: &str = "Nilai Akhir Manual";
const MAX_MANUAL_SCORES: usize = 200;

pub(crate) fn validate_manual_scores(scores: &[ManualScoreInput]) -> Result<(), AppError> {
    if scores.len() > MAX_MANUAL_SCORES {
        return Err(AppError::bad_request(
            "At most 200 manual score entries per request",
        ));
    }
    for entry in scores {
        if let Some(score) = entry.score
            && (!score.is_finite() || !(0.0..=100.0).contains(&score))
        {
            return Err(AppError::bad_request(
                "Manual score must be between 0 and 100",
            ));
        }
    }
    Ok(())
}

pub(crate) fn calculated_of(input: &SubjectGradeInput) -> Option<f64> {
    let mut plain = input.clone();
    plain.manual_score = None;
    calculate_subject_score(&plain).map(round2)
}

fn sort_submitted_rows(rows: &mut [SubmittedScoreRow]) {
    rows.sort_by(|a, b| {
        a.enrollment_id
            .cmp(&b.enrollment_id)
            .then_with(|| a.assessment_item_id.cmp(&b.assessment_item_id))
    });
}

pub(crate) fn has_unsent_changes(
    live: &[ReportCardScoreRow],
    submission: Option<&ScoreSubmissionRecord>,
    listed: &HashSet<Uuid>,
) -> bool {
    let Some(sub) = submission else {
        return !live.is_empty();
    };
    let mut live_rows = to_submitted_rows(live);
    sort_submitted_rows(&mut live_rows);
    let mut sub_rows: Vec<SubmittedScoreRow> = sub
        .rows
        .iter()
        .filter(|row| listed.contains(&row.enrollment_id))
        .cloned()
        .collect();
    sort_submitted_rows(&mut sub_rows);
    if live_rows != sub_rows {
        return true;
    }
    let mut live_weights = live.first().map_or_else(
        || sub.weights.clone(),
        |row| {
            row.assessment_item
                .teaching_assignment
                .assessment_weights
                .clone()
        },
    );
    let mut sub_weights = sub.weights.clone();
    live_weights.sort_by(|a, b| a.assessment_type.as_str().cmp(b.assessment_type.as_str()));
    sub_weights.sort_by(|a, b| a.assessment_type.as_str().cmp(b.assessment_type.as_str()));
    live_weights != sub_weights
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manual_scores_validation_enforces_range() {
        let id = Uuid::new_v4();
        assert!(
            validate_manual_scores(&[ManualScoreInput {
                enrollment_id: id,
                score: Some(100.0),
            }])
            .is_ok()
        );
        assert!(
            validate_manual_scores(&[ManualScoreInput {
                enrollment_id: id,
                score: Some(100.5),
            }])
            .is_err()
        );
        assert!(
            validate_manual_scores(&[ManualScoreInput {
                enrollment_id: id,
                score: Some(-1.0),
            }])
            .is_err()
        );
    }
}
