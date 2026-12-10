use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use super::academic_year_map;
use crate::modules::waves::domain::{WaveRow, validate_wave_dates, validate_wave_numbers};
use crate::modules::waves::dto::{CreateWaveRequest, WaveDto};
use crate::modules::waves::repo::{self, WaveRepoInput};
use crate::shared::audit::record_audit;
use crate::shared::http_utils::{parse_flexible_date, require_trimmed_non_empty};
use crate::state::AdmissionState;

fn build_create_input(req: CreateWaveRequest) -> Result<WaveRepoInput, AppError> {
    let name = require_trimmed_non_empty(
        &req.name,
        100,
        "Nama gelombang wajib diisi",
        "Nama gelombang maksimal 100 karakter",
    )?;
    let code = require_trimmed_non_empty(
        &req.code,
        30,
        "Kode gelombang wajib diisi",
        "Kode gelombang maksimal 30 karakter",
    )?;
    let start_date = parse_flexible_date(&req.start_date)?;
    let end_date = parse_flexible_date(&req.end_date)?;
    validate_wave_dates(start_date, end_date)?;
    validate_wave_numbers(req.quota, req.registration_fee)?;
    let description = req
        .description
        .map(|d| d.trim().to_owned())
        .filter(|d| !d.is_empty());
    Ok(WaveRepoInput {
        name,
        code,
        academic_year_id: req.academic_year_id,
        start_date,
        end_date,
        quota: req.quota,
        registration_fee: req.registration_fee,
        description,
        is_active: req.is_active.unwrap_or(true),
    })
}

async fn emit_wave_audit(state: &AdmissionState, actor_id: Uuid, wave: &WaveRow) {
    let actor_str = actor_id.to_string();
    let res_id = wave.id.to_string();
    record_audit(
        state.audit_log.as_ref(),
        Some(&actor_str),
        "admission.wave.create",
        "admission_waves",
        Some(&res_id),
        Some(json!({ "code": wave.code, "name": wave.name })),
    )
    .await;
}

pub(in crate::modules::waves) async fn execute(
    state: &AdmissionState,
    actor_id: Uuid,
    req: CreateWaveRequest,
) -> Result<WaveDto, AppError> {
    let input = build_create_input(req)?;
    if repo::reader::find_by_code(&state.pool, &input.code)
        .await?
        .is_some()
    {
        return Err(AppError::conflict(
            "DUPLICATE_CODE",
            format!("Admission wave code '{}' is already in use", input.code),
        ));
    }
    let created = repo::writer::create_wave(&state.pool, &input).await?;
    emit_wave_audit(state, actor_id, &created).await;
    let ay_map = academic_year_map(state, &[created.academic_year_id]).await?;
    let academic_year = ay_map.get(&created.academic_year_id).cloned();
    Ok(WaveDto::from_row(created, academic_year, None))
}
