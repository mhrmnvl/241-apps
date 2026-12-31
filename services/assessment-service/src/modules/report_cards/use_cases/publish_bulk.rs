use serde_json::json;
use service_kit::audit_log::audit;
use service_kit::auth::AuthenticatedUser;
use service_kit::error::AppError;
use uuid::Uuid;

use super::generate::bulk_generate_for_enrollments;
use crate::modules::report_cards::domain::BULK_GENERATE_ENROLLMENT_LIMIT;

use crate::modules::report_cards::dto::{PublishClassReportCardDto, UnpublishClassReportCardDto};
use crate::modules::report_cards::repo::commands_publish::{self, ClassKey};
use crate::modules::report_cards::repo::queries;
use crate::shared::report_card_builder::build_frozen_snapshots;
use crate::state::AssessmentState;

async fn collect_publish_targets(
    state: &AssessmentState,
    enrollment_ids: &[Uuid],
) -> Result<(usize, usize, Vec<(Uuid, Uuid)>), AppError> {
    let states = queries::find_states_by_enrollment_ids(&state.pool, enrollment_ids).await?;
    let mut already_published = 0_usize;
    let mut without_scores = 0_usize;
    let mut to_publish = Vec::new();
    for &enr_id in enrollment_ids {
        match states.get(&enr_id) {
            Some(found) if found.is_published => already_published += 1,
            Some(found) if found.total_average.is_some() => to_publish.push((found.id, enr_id)),
            _ => without_scores += 1,
        }
    }
    Ok((already_published, without_scores, to_publish))
}

async fn freeze_and_mark_published(
    state: &AssessmentState,
    classroom_id: Uuid,
    semester_id: Uuid,
    to_publish: Vec<(Uuid, Uuid)>,
) -> Result<usize, AppError> {
    if to_publish.is_empty() {
        return Ok(0);
    }
    let publish_enr_ids: Vec<Uuid> = to_publish.iter().map(|(_, eid)| *eid).collect();
    let mut snapshots =
        build_frozen_snapshots(state, classroom_id, semester_id, &publish_enr_ids).await?;
    let batch: Vec<(Uuid, Option<serde_json::Value>)> = to_publish
        .into_iter()
        .map(|(cid, eid)| (cid, snapshots.remove(&eid)))
        .collect();
    commands_publish::set_bulk_published_tx(
        &state.pool,
        ClassKey {
            classroom_id,
            semester_id,
        },
        &batch,
    )
    .await
}

pub(crate) async fn publish_class(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    classroom_id: Uuid,
    semester_id: Uuid,
) -> Result<PublishClassReportCardDto, AppError> {
    commands_publish::ensure_publishable(
        &state.pool,
        ClassKey {
            classroom_id,
            semester_id,
        },
    )
    .await?;
    let enrollments = state
        .enrollments
        .list_by_classroom(
            classroom_id,
            Some(semester_id),
            Some(BULK_GENERATE_ENROLLMENT_LIMIT),
        )
        .await?;
    bulk_generate_for_enrollments(state, classroom_id, semester_id, &enrollments).await?;
    let enr_ids: Vec<Uuid> = enrollments.iter().map(|e| e.id).collect();
    let (already_published, without_scores, to_publish) =
        collect_publish_targets(state, &enr_ids).await?;
    let published = freeze_and_mark_published(state, classroom_id, semester_id, to_publish).await?;
    let result = PublishClassReportCardDto {
        total: enrollments.len(),
        published,
        already_published,
        without_scores,
    };
    audit(
        state.audit_log.as_ref(),
        Some(user.user_id.clone()),
        "report-cards.publish-bulk",
        Some(classroom_id.to_string()),
        Some(json!({
            "classroomId": classroom_id,
            "semesterId": semester_id,
            "total": result.total,
            "published": result.published,
            "alreadyPublished": result.already_published,
            "withoutScores": result.without_scores,
        })),
    )
    .await;
    Ok(result)
}

pub(crate) async fn unpublish_class(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    classroom_id: Uuid,
    semester_id: Uuid,
) -> Result<UnpublishClassReportCardDto, AppError> {
    let enrollments = state
        .enrollments
        .list_by_classroom(
            classroom_id,
            Some(semester_id),
            Some(BULK_GENERATE_ENROLLMENT_LIMIT),
        )
        .await?;
    let enr_ids: Vec<Uuid> = enrollments.iter().map(|e| e.id).collect();
    let unpublished = commands_publish::set_bulk_unpublished_clear_snapshots(
        &state.pool,
        ClassKey {
            classroom_id,
            semester_id,
        },
        &enr_ids,
    )
    .await?;
    let result = UnpublishClassReportCardDto {
        total: enrollments.len(),
        unpublished,
    };
    audit(
        state.audit_log.as_ref(),
        Some(user.user_id.clone()),
        "report-cards.unpublish-bulk",
        Some(classroom_id.to_string()),
        Some(json!({
            "classroomId": classroom_id,
            "semesterId": semester_id,
            "total": result.total,
            "unpublished": result.unpublished,
        })),
    )
    .await;
    Ok(result)
}
