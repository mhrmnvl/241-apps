use platform_core::error::AppError;
use platform_core::patch::PatchField;
use serde_json::json;
use uuid::Uuid;

use super::academic_year_map;
use crate::modules::waves::domain::{WaveRow, validate_wave_dates, validate_wave_numbers};
use crate::modules::waves::dto::{UpdateWaveRequest, WaveDto};
use crate::modules::waves::repo::{self, WaveRepoInput};
use crate::shared::audit::record_audit;
use crate::shared::http_utils::{parse_flexible_date, require_trimmed_non_empty};
use crate::state::AdmissionState;

fn merge_update_input(
    existing: WaveRow,
    req: UpdateWaveRequest,
) -> Result<WaveRepoInput, AppError> {
    let name = match req.name {
        Some(raw) => require_trimmed_non_empty(
            &raw,
            100,
            "Nama gelombang wajib diisi",
            "Nama gelombang maksimal 100 karakter",
        )?,
        None => existing.name,
    };
    let code = match req.code {
        Some(raw) => require_trimmed_non_empty(
            &raw,
            30,
            "Kode gelombang wajib diisi",
            "Kode gelombang maksimal 30 karakter",
        )?,
        None => existing.code,
    };
    let start_date = match req.start_date.as_deref() {
        Some(raw) => parse_flexible_date(raw)?,
        None => existing.start_date,
    };
    let end_date = match req.end_date.as_deref() {
        Some(raw) => parse_flexible_date(raw)?,
        None => existing.end_date,
    };
    validate_wave_dates(start_date, end_date)?;
    let quota = req.quota.unwrap_or(existing.quota);
    let registration_fee = req.registration_fee.unwrap_or(existing.registration_fee);
    validate_wave_numbers(quota, registration_fee)?;
    let description = match req.description.normalize() {
        PatchField::Unchanged => existing.description,
        PatchField::Clear => None,
        PatchField::Set(v) => Some(v),
    };
    Ok(WaveRepoInput {
        name,
        code,
        academic_year_id: req.academic_year_id.unwrap_or(existing.academic_year_id),
        start_date,
        end_date,
        quota,
        registration_fee,
        description,
        is_active: req.is_active.unwrap_or(existing.is_active),
    })
}

async fn emit_wave_update_audit(state: &AdmissionState, actor_id: Uuid, wave: &WaveRow) {
    let actor_str = actor_id.to_string();
    let res_id = wave.id.to_string();
    record_audit(
        state.audit_log.as_ref(),
        Some(&actor_str),
        "admission.wave.update",
        "admission_waves",
        Some(&res_id),
        Some(json!({ "code": wave.code, "name": wave.name })),
    )
    .await;
}

pub(in crate::modules::waves) async fn execute(
    state: &AdmissionState,
    actor_id: Uuid,
    id: Uuid,
    req: UpdateWaveRequest,
) -> Result<WaveDto, AppError> {
    let (existing, _) = repo::reader::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("Admission wave not found"))?;
    let existing_code = existing.code.clone();
    let input = merge_update_input(existing, req)?;
    if input.code != existing_code
        && repo::reader::find_by_code(&state.pool, &input.code)
            .await?
            .is_some()
    {
        return Err(AppError::conflict(
            "DUPLICATE_CODE",
            format!("Admission wave code '{}' is already in use", input.code),
        ));
    }
    let updated = repo::writer::update_wave(&state.pool, id, &input).await?;
    emit_wave_update_audit(state, actor_id, &updated).await;
    let ay_map = academic_year_map(state, &[updated.academic_year_id]).await?;
    let academic_year = ay_map.get(&updated.academic_year_id).cloned();
    Ok(WaveDto::from_row(updated, academic_year, None))
}
