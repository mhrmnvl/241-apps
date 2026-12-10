use platform_core::error::AppError;
use uuid::Uuid;

use crate::shared::grading::dense_rank;

pub(crate) const BULK_GENERATE_ENROLLMENT_LIMIT: i64 = 200;
pub(crate) const MAX_AVERAGES_ENROLLMENT_IDS: usize = 1000;
pub(crate) const AUDIT_RESOURCE: &str = "report_cards";
pub(crate) const AUDIT_PUBLISHED: &str = "REPORT_CARD_PUBLISHED";
pub(crate) const AUDIT_UNPUBLISHED: &str = "REPORT_CARD_UNPUBLISHED";
pub(crate) const AUDIT_BULK_PUBLISHED: &str = "REPORT_CARDS_BULK_PUBLISHED";
pub(crate) const AUDIT_BULK_UNPUBLISHED: &str = "REPORT_CARDS_BULK_UNPUBLISHED";

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct RankCandidate {
    pub id: Uuid,
    pub enrollment_id: Uuid,
    pub total_average: f64,
    pub current_rank: Option<i32>,
    pub is_published: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DraftRankPlan {
    pub updates: Vec<(Uuid, i32)>,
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
    let values: Vec<Option<f64>> = candidates
        .iter()
        .map(|item| Some(item.total_average))
        .collect();
    let ranks = dense_rank(&values);
    let mut updates = Vec::new();
    let mut target_rank = None;
    for (candidate, computed) in candidates.iter().zip(ranks) {
        let Some(rank_value) = computed else {
            continue;
        };
        if !candidate.is_published && candidate.current_rank != Some(rank_value) {
            updates.push((candidate.id, rank_value));
        }
        if target_enrollment_id == Some(candidate.enrollment_id) {
            target_rank = Some(rank_value);
        }
    }
    DraftRankPlan {
        updates,
        target_rank,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn published_cards_enter_rank_pool_without_getting_mutated() {
        let pub_id = Uuid::new_v4();
        let pub_enr = Uuid::new_v4();
        let draft_hi_id = Uuid::new_v4();
        let draft_hi_enr = Uuid::new_v4();
        let draft_lo_id = Uuid::new_v4();
        let draft_lo_enr = Uuid::new_v4();
        let plan = compute_draft_rank_updates(
            &[
                RankCandidate {
                    id: pub_id,
                    enrollment_id: pub_enr,
                    total_average: 90.0,
                    current_rank: Some(1),
                    is_published: true,
                },
                RankCandidate {
                    id: draft_hi_id,
                    enrollment_id: draft_hi_enr,
                    total_average: 95.0,
                    current_rank: None,
                    is_published: false,
                },
                RankCandidate {
                    id: draft_lo_id,
                    enrollment_id: draft_lo_enr,
                    total_average: 80.0,
                    current_rank: Some(2),
                    is_published: false,
                },
            ],
            Some(draft_hi_enr),
        );
        assert_eq!(plan.target_rank, Some(1));
        assert_eq!(plan.updates, vec![(draft_hi_id, 1), (draft_lo_id, 3)]);
    }

    #[test]
    fn averages_ids_limit_rejects_over_thousand() {
        let ids = vec![Uuid::new_v4(); MAX_AVERAGES_ENROLLMENT_IDS + 1];
        assert!(validate_averages_ids(&ids).is_err());
    }
}
