use std::str::FromStr;

use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use crate::modules::exam_activities::domain::PolicyPresetRecord;
use crate::modules::exam_activities::dtos::UpdateActivityPolicyRequest;
use crate::modules::exam_activities::repo;
use crate::shared::policy::ExamType;
use crate::state::ExamState;

use super::audit_preset_mirror;

pub(crate) async fn list_presets(state: &ExamState) -> Result<Vec<PolicyPresetRecord>, AppError> {
    repo::presets::list_presets(&state.pool).await
}

pub(crate) async fn update_preset(
    state: &ExamState,
    actor_id: Uuid,
    exam_type_str: &str,
    req: UpdateActivityPolicyRequest,
) -> Result<PolicyPresetRecord, AppError> {
    let exam_type = ExamType::from_str(exam_type_str)
        .map_err(|_| AppError::bad_request("UNKNOWN_EXAM_TYPE"))?;
    let patch_val = serde_json::to_value(&req).map_err(|e| AppError::internal(e.to_string()))?;
    let updated = repo::presets::update_preset(&state.pool, exam_type, &patch_val)
        .await?
        .ok_or_else(|| AppError::not_found("POLICY_PRESET_NOT_FOUND"))?;
    audit_preset_mirror(
        state,
        actor_id,
        updated.id,
        json!({
            "resourceId": updated.id,
            "type": exam_type.as_str()
        }),
    )
    .await;
    Ok(updated)
}
