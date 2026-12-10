use chrono::{Datelike, NaiveDate};
use platform_core::audit_log::{AuditLogEntry, safe_write_audit};
use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use super::super::domain::DailyPresenceRow;
use super::super::domain::correction::compute_patch_plan;
use super::super::http::dto::{DailyPresenceDto, UpdateDailyPresenceInput};
use super::super::repo;
use crate::modules::attendance_periods;
use crate::modules::credentials::domain::validate_reason;
use crate::state::PresenceState;

async fn write_correct_audit(
    state: &PresenceState,
    actor_id: Uuid,
    updated: &DailyPresenceRow,
    reason: &str,
) {
    safe_write_audit(
        state.audit_log.as_ref(),
        AuditLogEntry {
            user_id: Some(actor_id.to_string()),
            action: "presence-record.correct".to_owned(),
            resource: "presence-record".to_owned(),
            resource_id: Some(updated.id.to_string()),
            metadata: Some(json!({
                "subjectUserId": updated.user_id,
                "date": updated.date.to_string(),
                "reason": reason,
            })),
            ip_address: None,
            user_agent: None,
        },
    )
    .await;
}

async fn apply_update_in_tx(
    state: &PresenceState,
    actor_id: Uuid,
    id: Uuid,
    date: NaiveDate,
    input: UpdateDailyPresenceInput,
    reason: &str,
) -> Result<DailyPresenceRow, AppError> {
    let mut tx = state.pool.begin().await?;
    let month_i32 = i32::try_from(date.month()).unwrap_or(1);
    if attendance_periods::lock_periods_shared_and_check_closed_in_tx(
        &mut tx,
        &[(date.year(), month_i32)],
    )
    .await?
    {
        return Err(AppError::conflict(
            "PERIOD_CLOSED",
            "Periode presensi bulan ini sudah ditutup",
        ));
    }
    let locked = repo::queries::find_by_id_for_update_in_tx(&mut tx, id)
        .await?
        .ok_or_else(|| AppError::not_found("Catatan presensi harian tidak ditemukan"))?;
    if locked.user_id == actor_id {
        return Err(AppError::forbidden(
            "Tidak dapat mengubah catatan presensi milik sendiri",
        ));
    }
    let plan = compute_patch_plan(
        &locked,
        input.check_in_at,
        input.check_out_at,
        input.status,
        input.note,
    )?;
    let updated = repo::commands::apply_patch_in_tx(&mut tx, id, &plan, reason, actor_id).await?;
    tx.commit().await?;
    Ok(updated)
}

pub(crate) async fn execute(
    state: &PresenceState,
    actor_id: Uuid,
    id: Uuid,
    input: UpdateDailyPresenceInput,
) -> Result<DailyPresenceDto, AppError> {
    let reason = validate_reason(&input.reason)?;
    let existing = repo::queries::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("Catatan presensi harian tidak ditemukan"))?;
    if existing.user_id == actor_id {
        return Err(AppError::forbidden(
            "Tidak dapat mengubah catatan presensi milik sendiri",
        ));
    }
    let month_i32 = i32::try_from(existing.date.month()).unwrap_or(1);
    if attendance_periods::is_closed(&state.pool, existing.date.year(), month_i32).await? {
        return Err(AppError::conflict(
            "PERIOD_CLOSED",
            "Periode presensi bulan ini sudah ditutup",
        ));
    }

    let updated = apply_update_in_tx(state, actor_id, id, existing.date, input, &reason).await?;
    write_correct_audit(state, actor_id, &updated, &reason).await;

    Ok(DailyPresenceDto::from(updated))
}
