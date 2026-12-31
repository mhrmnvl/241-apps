use serde_json::json;
use service_kit::audit_log::audit;
use service_kit::auth::AuthenticatedUser;
use service_kit::error::AppError;
use service_kit::patch::PatchField;
use uuid::Uuid;

use super::decorate::decorate_one;
use super::generate::generate_report_card;

use crate::modules::report_cards::dto::ReportCardDto;
use crate::modules::report_cards::repo::commands_publish::{self, ClassKey};
use crate::modules::report_cards::repo::queries;
use crate::shared::report_card_builder::build_frozen_snapshots;
use crate::state::AssessmentState;

fn not_found() -> AppError {
    AppError::not_found("REPORT_CARD_NOT_FOUND")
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
    let class = find_class(state, enrollment_id)
        .await?
        .ok_or_else(not_found)?;
    commands_publish::ensure_publishable(&state.pool, class).await?;
    let regenerated =
        generate_report_card(state, enrollment_id, &PatchField::Unchanged, false).await?;
    if regenerated.total_average.is_none() {
        return Err(AppError::bad_request("REPORT_CARD_AVERAGE_MISSING"));
    }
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
            .ok_or_else(not_found)?;
    audit(
        state.audit_log.as_ref(),
        Some(user.user_id.clone()),
        "report-cards.publish",
        Some(id.to_string()),
        Some(json!({ "enrollmentId": enrollment_id })),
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
        .ok_or_else(not_found)?;
    if !existing.is_published {
        return publish_draft(state, user, id, existing.enrollment_id).await;
    }
    let class = find_class(state, existing.enrollment_id).await?;
    let row = commands_publish::set_unpublished_clear_snapshot(&state.pool, class, id)
        .await?
        .ok_or_else(not_found)?;
    audit(
        state.audit_log.as_ref(),
        Some(user.user_id.clone()),
        "report-cards.unpublish",
        Some(id.to_string()),
        Some(json!({ "enrollmentId": existing.enrollment_id })),
    )
    .await;
    decorate_one(state, row).await
}
