use jiff::Timestamp;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::exam_packages::domain::AdjustedPackageItemKey;
use crate::modules::exam_packages::dtos::AdjustPackageItemKeyRequest;
use crate::modules::exam_packages::repo;
use crate::modules::exam_packages::repo::rescore::ItemKeyAdjustment;
use crate::modules::exam_packages::use_cases::audit_package_action;
use crate::modules::questions::{
    ItemResolution, MAX_REASON_LENGTH, QuestionPin, assert_recovery_reason, find_pinned_versions,
    prepare_key_override,
};
use crate::state::ExamState;

fn validate_adjust_reason_and_presence(
    req: &AdjustPackageItemKeyRequest,
) -> Result<String, AppError> {
    let reason = assert_recovery_reason(Some(&req.reason))?;
    if req.reason.trim().chars().count() > MAX_REASON_LENGTH {
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", "reason")
            .with("max", 300));
    }
    if req.resolution == ItemResolution::KeyOverride
        && req.override_content.as_ref().is_none_or(Value::is_null)
    {
        return Err(AppError::bad_request("KEY_OVERRIDE_REQUIRED"));
    }
    Ok(reason)
}

async fn resolve_override_content(
    pool: &PgPool,
    resolution: ItemResolution,
    pin: QuestionPin,
    override_content: Option<Value>,
) -> Result<Option<Value>, AppError> {
    if resolution != ItemResolution::KeyOverride {
        return Ok(None);
    }
    let candidate = override_content
        .filter(|v| !v.is_null())
        .ok_or_else(|| AppError::bad_request("KEY_OVERRIDE_REQUIRED"))?;
    let pinned = find_pinned_versions(pool, &[pin])
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| AppError::not_found("QUESTION_NOT_FOUND"))?;
    let normalized = prepare_key_override(pinned.question_type, &pinned.content, &candidate)?;
    let stored = serde_json::to_value(&normalized)
        .map_err(|err| AppError::internal(format!("serialize key override: {err}")))?;
    Ok(Some(stored))
}

async fn find_target_pin(
    pool: &PgPool,
    package_id: Uuid,
    item_id: Uuid,
) -> Result<QuestionPin, AppError> {
    let pkg = repo::read::find_by_id(pool, package_id)
        .await?
        .ok_or_else(|| AppError::not_found("EXAM_PACKAGE_NOT_FOUND"))?;
    pkg.items
        .iter()
        .find(|row| row.id == item_id || row.question_id == item_id)
        .map(|row| QuestionPin {
            question_id: row.question_id,
            number: row.question_version,
        })
        .ok_or_else(|| AppError::not_found("QUESTION_NOT_IN_PACKAGE"))
}

pub(crate) async fn adjust_item_key(
    state: &ExamState,
    user: &AuthenticatedUser,
    package_id: Uuid,
    item_id: Uuid,
    req: AdjustPackageItemKeyRequest,
) -> Result<AdjustedPackageItemKey, AppError> {
    let reason = validate_adjust_reason_and_presence(&req)?;
    let pin = find_target_pin(&state.pool, package_id, item_id).await?;
    let stored_override =
        resolve_override_content(&state.pool, req.resolution, pin, req.override_content).await?;

    let actor_id = user.user_uuid()?;
    let rescored_sessions = repo::rescore::adjust_item_key_and_rescore(
        &state.pool,
        &ItemKeyAdjustment {
            package_id,
            question_id: pin.question_id,
            resolution: req.resolution,
            override_content: stored_override,
            adjusted_by_id: actor_id,
            adjusted_reason: reason,
            adjusted_at: Timestamp::now(),
        },
    )
    .await?;
    audit_package_action(
        state,
        actor_id,
        "exam-packages.adjust-key",
        package_id,
        json!({
            "packageId": package_id,
            "questionId": pin.question_id,
            "resolution": req.resolution,
            "rescoredSessions": rescored_sessions
        }),
    )
    .await;
    Ok(AdjustedPackageItemKey {
        package_id,
        question_id: pin.question_id,
        resolution: req.resolution,
        rescored_sessions,
    })
}
