use std::collections::HashSet;
use std::hash::BuildHasher;

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::shared::grading::ReportCardScoreRow;
use crate::shared::submission_rows::{ScoreSubmissionRecord, SubmittedScoreRow, to_submitted_rows};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SubmissionStatus {
    NotSubmitted,
    Submitted,
    Outdated,
}

impl SubmissionStatus {
    pub const fn of(is_submitted: bool, has_unsent_changes: bool) -> Self {
        match (is_submitted, has_unsent_changes) {
            (false, _) => Self::NotSubmitted,
            (true, true) => Self::Outdated,
            (true, false) => Self::Submitted,
        }
    }
}

fn sort_submitted_rows(rows: &mut [SubmittedScoreRow]) {
    rows.sort_by(|a, b| {
        a.enrollment_id
            .cmp(&b.enrollment_id)
            .then_with(|| a.assessment_item_id.cmp(&b.assessment_item_id))
    });
}

pub fn has_unsent_scores<S: BuildHasher>(
    live: &[ReportCardScoreRow],
    submission: Option<&ScoreSubmissionRecord>,
    listed: &HashSet<Uuid, S>,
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
