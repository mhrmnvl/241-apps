use chrono::Datelike;
use platform_core::audit_log::{AuditLogEntry, safe_write_audit};
use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use super::super::domain::DailyPresenceRow;
use super::super::domain::correction::validate_optional_note;
use super::super::http::dto::{CreateDailyPresenceInput, DailyPresenceDto};
use super::super::repo;
use super::super::repo::commands::InsertManualParams;
use crate::modules::credentials::domain::validate_reason;
use crate::modules::{attendance_periods, work_patterns};
use crate::shared::date::parse_flexible_date;
use crate::state::PresenceState;

async fn write_create_audit(
    state: &PresenceState,
    actor_id: Uuid,
    created: &DailyPresenceRow,
    reason: &str,
) {
    safe_write_audit(
        state.audit_log.as_ref(),
        AuditLogEntry {
            user_id: Some(actor_id.to_string()),
            action: "presence-record.create".to_owned(),
            resource: "presence-record".to_owned(),
            resource_id: Some(created.id.to_string()),
            metadata: Some(json!({
                "subjectUserId": created.user_id,
                "date": created.date.to_string(),
                "status": created.status,
                "reason": reason,
            })),
            ip_address: None,
            user_agent: None,
        },
    )
    .await;
}

pub(crate) async fn execute(
    state: &PresenceState,
    actor_id: Uuid,
    input: CreateDailyPresenceInput,
) -> Result<DailyPresenceDto, AppError> {
    let date = parse_flexible_date(&input.date)?;
    let note = validate_optional_note(input.note)?;
    let reason = validate_reason(&input.reason)?;
    let month_i32 = i32::try_from(date.month()).unwrap_or(1);
    let pattern =
        work_patterns::resolve_for_user_and_date(&state.pool, input.user_id, date).await?;

    let mut tx = state.pool.begin().await?;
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
    let created = repo::commands::insert_manual_in_tx(
        &mut tx,
        InsertManualParams {
            user_id: input.user_id,
            subject_type: input.subject_type,
            date,
            status: input.status,
            check_in_at: input.check_in_at,
            check_out_at: input.check_out_at,
            work_pattern_id: pattern.work_pattern_id,
            note,
        },
    )
    .await?;
    tx.commit().await?;

    write_create_audit(state, actor_id, &created, &reason).await;
    Ok(DailyPresenceDto::from(created))
}
