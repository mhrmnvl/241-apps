use std::str::FromStr;

use serde_json::json;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_activities::domain::PolicyPresetRecord;
use crate::modules::exam_activities::dtos::UpdateActivityPolicyRequest;
use crate::modules::exam_activities::repo;
use crate::shared::policy::{ExamType, default_policy, parse_policy};
use crate::state::ExamState;

use super::audit_preset_mirror;

pub(crate) async fn list_presets(state: &ExamState) -> Result<Vec<PolicyPresetRecord>, ExamError> {
    repo::presets::list_presets(&state.pool).await
}

pub(crate) async fn update_preset(
    state: &ExamState,
    actor_id: Uuid,
    exam_type_str: &str,
    req: UpdateActivityPolicyRequest,
) -> Result<PolicyPresetRecord, ExamError> {
    let exam_type = ExamType::from_str(exam_type_str)
        .map_err(|_| ExamError::bad_request("Jenis kegiatan tidak dikenal"))?;
    let (_, current_val) = repo::presets::find_preset(&state.pool, exam_type)
        .await?
        .ok_or_else(|| ExamError::not_found("Preset kebijakan tidak ditemukan"))?;
    let before = parse_policy(&current_val, default_policy(exam_type))?;
    let patch_val = serde_json::to_value(&req).map_err(|e| ExamError::internal(e.to_string()))?;
    let after = parse_policy(&patch_val, before)?;
    let updated = repo::presets::update_preset(&state.pool, exam_type, after)
        .await?
        .ok_or_else(|| ExamError::not_found("Preset kebijakan tidak ditemukan"))?;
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
