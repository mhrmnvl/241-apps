use platform_core::audit_log::safe_write_audit;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use super::generate::bulk_generate_report_cards;
use super::publish::audit_entry;
use crate::modules::report_cards::domain::{
    AUDIT_BULK_PUBLISHED, AUDIT_BULK_UNPUBLISHED, BULK_GENERATE_ENROLLMENT_LIMIT,
};
use crate::modules::report_cards::dtos::{PublishClassReportCardDto, UnpublishClassReportCardDto};
use crate::modules::report_cards::repo::{commands_publish, queries};
use crate::platform::enrollment_lookup::EnrollmentSummary;
use crate::shared::rapor_builder::build_frozen_snapshots;
use crate::state::AssessmentState;

async fn collect_publish_targets(
    state: &AssessmentState,
    enrollments: &[EnrollmentSummary],
) -> Result<(usize, usize, Vec<(Uuid, Uuid)>), AppError> {
    let mut already_published = 0_usize;
    let mut without_scores = 0_usize;
    let mut to_publish = Vec::new();
    for enr in enrollments {
        let card = queries::find_by_enrollment_id(&state.pool, enr.id).await?;
        match card {
            Some(found) if found.is_published => already_published += 1,
            Some(found) if found.total_average.is_some() => to_publish.push((found.id, enr.id)),
            _ => without_scores += 1,
        }
    }
    Ok((already_published, without_scores, to_publish))
}

pub(crate) async fn publish_class(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    classroom_id: Uuid,
    semester_id: Uuid,
) -> Result<PublishClassReportCardDto, AppError> {
    bulk_generate_report_cards(state, classroom_id, semester_id).await?;
    let enrollments = state
        .enrollments
        .list_by_classroom(
            classroom_id,
            Some(semester_id),
            Some(BULK_GENERATE_ENROLLMENT_LIMIT),
        )
        .await?;
    let (already_published, without_scores, to_publish) =
        collect_publish_targets(state, &enrollments).await?;
    let published = if to_publish.is_empty() {
        0
    } else {
        let enr_ids: Vec<Uuid> = to_publish.iter().map(|(_, eid)| *eid).collect();
        let mut snapshots =
            build_frozen_snapshots(state, classroom_id, semester_id, &enr_ids).await?;
        let batch: Vec<(Uuid, Option<serde_json::Value>)> = to_publish
            .into_iter()
            .map(|(cid, eid)| (cid, snapshots.remove(&eid)))
            .collect();
        commands_publish::set_bulk_published_tx(&state.pool, &batch).await?
    };
    let result = PublishClassReportCardDto {
        total: enrollments.len(),
        published,
        already_published,
        without_scores,
    };
    safe_write_audit(
        state.audit_log.as_ref(),
        audit_entry(
            user,
            AUDIT_BULK_PUBLISHED,
            classroom_id,
            json!({
                "classroomId": classroom_id,
                "semesterId": semester_id,
                "total": result.total,
                "published": result.published,
                "alreadyPublished": result.already_published,
                "withoutScores": result.without_scores,
            }),
        ),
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
    let unpublished =
        commands_publish::set_bulk_unpublished_clear_snapshots(&state.pool, &enr_ids).await?;
    let result = UnpublishClassReportCardDto {
        total: enrollments.len(),
        unpublished,
    };
    safe_write_audit(
        state.audit_log.as_ref(),
        audit_entry(
            user,
            AUDIT_BULK_UNPUBLISHED,
            classroom_id,
            json!({
                "classroomId": classroom_id,
                "semesterId": semester_id,
                "total": result.total,
                "unpublished": result.unpublished,
            }),
        ),
    )
    .await;
    Ok(result)
}
