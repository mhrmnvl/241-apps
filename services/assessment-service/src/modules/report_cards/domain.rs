use platform_core::error::AppError;
use uuid::Uuid;

use crate::shared::grading::{class_averages, competition_rank};

pub(crate) const BULK_GENERATE_ENROLLMENT_LIMIT: i64 = 200;
pub(crate) const MAX_AVERAGES_ENROLLMENT_IDS: usize = 1000;
pub(crate) const AUDIT_RESOURCE: &str = "report_cards";
pub(crate) const AUDIT_PUBLISHED: &str = "REPORT_CARD_PUBLISHED";
pub(crate) const AUDIT_UNPUBLISHED: &str = "REPORT_CARD_UNPUBLISHED";
pub(crate) const AUDIT_BULK_PUBLISHED: &str = "REPORT_CARDS_BULK_PUBLISHED";
pub(crate) const AUDIT_BULK_UNPUBLISHED: &str = "REPORT_CARDS_BULK_UNPUBLISHED";

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct RankCandidate {
    pub id: Uuid,
    pub enrollment_id: Uuid,
    pub total_average: f64,
    pub current_rank: Option<i32>,
    pub is_published: bool,
    pub subjects: Vec<(Uuid, f64)>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct DraftCardUpdate {
    pub id: Uuid,
    pub total_average: f64,
    pub rank: Option<i32>,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct DraftRankPlan {
    pub updates: Vec<DraftCardUpdate>,
    pub target_average: Option<f64>,
    pub target_rank: Option<i32>,
}

pub(crate) fn validate_averages_ids(ids: &[Uuid]) -> Result<(), AppError> {
    if ids.len() > MAX_AVERAGES_ENROLLMENT_IDS {
        return Err(AppError::bad_request(
            "At most 1000 enrollmentIds may be requested at once",
        ));
    }
    Ok(())
}

pub(crate) fn compute_draft_rank_updates(
    candidates: &[RankCandidate],
    target_enrollment_id: Option<Uuid>,
) -> DraftRankPlan {
    let subject_lists: Vec<Vec<(Uuid, f64)>> =
        candidates.iter().map(|c| c.subjects.clone()).collect();
    let computed_averages = class_averages(&subject_lists);
    let effective: Vec<Option<f64>> = candidates
        .iter()
        .zip(computed_averages)
        .map(|(c, avg)| Some(avg.unwrap_or(c.total_average)))
        .collect();
    let ranks = competition_rank(&effective);
    let mut updates = Vec::new();
    let mut target_average = None;
    let mut target_rank = None;
    for ((candidate, avg_opt), rank_val) in candidates.iter().zip(effective).zip(ranks) {
        let total_average = avg_opt.unwrap_or(candidate.total_average);
        let avg_changed = (total_average - candidate.total_average).abs() > 1e-9;
        let rank_changed = rank_val != candidate.current_rank;
        if !candidate.is_published && (avg_changed || rank_changed) {
            updates.push(DraftCardUpdate {
                id: candidate.id,
                total_average,
                rank: rank_val,
            });
        }
        if target_enrollment_id == Some(candidate.enrollment_id) {
            target_average = Some(total_average);
            target_rank = rank_val;
        }
    }
    DraftRankPlan {
        updates,
        target_average,
        target_rank,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn published_cards_enter_rank_pool_without_getting_mutated() {
        let (pub_id, pub_enr) = (Uuid::new_v4(), Uuid::new_v4());
        let (draft_hi_id, draft_hi_enr) = (Uuid::new_v4(), Uuid::new_v4());
        let (draft_lo_id, draft_lo_enr) = (Uuid::new_v4(), Uuid::new_v4());
        let (sub_1, sub_2) = (Uuid::new_v4(), Uuid::new_v4());
        let plan = compute_draft_rank_updates(
            &[
                RankCandidate {
                    id: pub_id,
                    enrollment_id: pub_enr,
                    total_average: 90.0,
                    current_rank: Some(1),
                    is_published: true,
                    subjects: vec![(sub_1, 90.0), (sub_2, 90.0)],
                },
                RankCandidate {
                    id: draft_hi_id,
                    enrollment_id: draft_hi_enr,
                    total_average: 95.0,
                    current_rank: None,
                    is_published: false,
                    subjects: vec![(sub_1, 95.0), (sub_2, 95.0)],
                },
                RankCandidate {
                    id: draft_lo_id,
                    enrollment_id: draft_lo_enr,
                    total_average: 80.0,
                    current_rank: Some(2),
                    is_published: false,
                    subjects: vec![(sub_1, 80.0)],
                },
            ],
            Some(draft_hi_enr),
        );
        assert_eq!(plan.target_average, Some(95.0));
        assert_eq!(plan.target_rank, Some(1));
        assert_eq!(
            plan.updates,
            vec![
                DraftCardUpdate {
                    id: draft_hi_id,
                    total_average: 95.0,
                    rank: Some(1),
                },
                DraftCardUpdate {
                    id: draft_lo_id,
                    total_average: 40.0,
                    rank: Some(3),
                },
            ]
        );
    }

    #[test]
    fn averages_ids_limit_rejects_over_thousand() {
        let ids = vec![Uuid::new_v4(); MAX_AVERAGES_ENROLLMENT_IDS + 1];
        assert!(validate_averages_ids(&ids).is_err());
    }
}
