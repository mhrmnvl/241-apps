use platform_core::audit_log::{AuditLogEntry, safe_write_audit};
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use platform_core::patch::PatchField;
use serde_json::json;
use uuid::Uuid;

use super::decorate::decorate_one;
use super::generate::generate_report_card;
use crate::modules::report_cards::domain::{AUDIT_PUBLISHED, AUDIT_RESOURCE, AUDIT_UNPUBLISHED};
use crate::modules::report_cards::dtos::ReportCardDto;
use crate::modules::report_cards::repo::commands_publish::{self, ClassKey};
use crate::modules::report_cards::repo::queries;
use crate::shared::rapor_builder::build_frozen_snapshots;
use crate::state::AssessmentState;

const MISSING_AVG_MSG: &str = "Cannot publish report card without calculated total average grades";

fn not_found(id: Uuid) -> AppError {
    AppError::not_found(format!("ReportCard with ID {id} not found"))
}

pub(super) fn audit_entry(
    user: &AuthenticatedUser,
    action: &str,
    resource_id: Uuid,
    metadata: serde_json::Value,
) -> AuditLogEntry {
    AuditLogEntry {
        user_id: Some(user.user_id.clone()),
        action: action.to_owned(),
        resource: AUDIT_RESOURCE.to_owned(),
        resource_id: Some(resource_id.to_string()),
        metadata: Some(metadata),
        ip_address: None,
        user_agent: None,
    }
}

async fn find_class(
    state: &AssessmentState,
    enrollment_id: Uuid,
) -> Result<Option<ClassKey>, AppError> {
    let enrollment = state.enrollments.find_summary(enrollment_id).await?;
    Ok(enrollment.map(|enrollment| ClassKey {
        classroom_id: enrollment.classroom_id,
        semester_id: enrollment.semester_id,
    }))
}

async fn publish_draft(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    id: Uuid,
    enrollment_id: Uuid,
) -> Result<ReportCardDto, AppError> {
    let regenerated =
        generate_report_card(state, enrollment_id, &PatchField::Unchanged, false).await?;
    if regenerated.total_average.is_none() {
        return Err(AppError::bad_request(MISSING_AVG_MSG));
    }
    let class = find_class(state, enrollment_id)
        .await?
        .ok_or_else(|| not_found(id))?;
    let snapshot = build_frozen_snapshots(
        state,
        class.classroom_id,
        class.semester_id,
        &[enrollment_id],
    )
    .await?
    .remove(&enrollment_id);
    let row =
        commands_publish::set_published_with_snapshot(&state.pool, class, id, snapshot.as_ref())
            .await?
            .ok_or_else(|| not_found(id))?;
    safe_write_audit(
        state.audit_log.as_ref(),
        audit_entry(
            user,
            AUDIT_PUBLISHED,
            id,
            json!({ "enrollmentId": enrollment_id }),
        ),
    )
    .await;
    decorate_one(state, row).await
}

pub(crate) async fn toggle_publish(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    id: Uuid,
) -> Result<ReportCardDto, AppError> {
    let existing = queries::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| not_found(id))?;
    if !existing.is_published {
        return publish_draft(state, user, id, existing.enrollment_id).await;
    }
    let class = find_class(state, existing.enrollment_id).await?;
    let row = commands_publish::set_unpublished_clear_snapshot(&state.pool, class, id)
        .await?
        .ok_or_else(|| not_found(id))?;
    safe_write_audit(
        state.audit_log.as_ref(),
        audit_entry(
            user,
            AUDIT_UNPUBLISHED,
            id,
            json!({ "enrollmentId": existing.enrollment_id }),
        ),
    )
    .await;
    decorate_one(state, row).await
}
