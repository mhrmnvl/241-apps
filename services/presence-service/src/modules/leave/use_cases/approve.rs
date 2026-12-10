use chrono::Datelike;
use platform_core::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use super::super::domain::{
    LeaveRequestRow, LeaveRequestStatus, LeaveTypeRow, LeaveTypeSummary, check_quota_sufficiency,
    distinct_year_months,
};
use super::super::http::dto::LeaveRequestDto;
use super::super::repo::balances::{
    acquire_quota_lock_in_tx, count_used_days_in_tx, resolve_effective_quota_in_tx,
};
use super::super::repo::decisions::{lock_request_for_update_in_tx, update_decision_in_tx};
use super::super::repo::requests::{find_days_for_request, find_request_with_type};
use super::super::repo::types::find_leave_type;
use super::build_leave_request_dto;
use crate::modules::credentials::PresenceSubjectType;
use crate::modules::daily_records::PresenceDayStatus;
use crate::modules::{attendance_periods, credentials, daily_records};
use crate::shared::error::PresenceHttpError;
use crate::state::PresenceState;

async fn enforce_quota_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    req: &LeaveRequestRow,
    leave_type: &LeaveTypeRow,
) -> Result<(), PresenceHttpError> {
    if !leave_type.consumes_quota {
        return Ok(());
    }
    let year = req.start_date.year();
    acquire_quota_lock_in_tx(tx, req.requester_id, req.leave_type_id, year).await?;
    let quota = resolve_effective_quota_in_tx(
        tx,
        req.requester_id,
        req.leave_type_id,
        year,
        leave_type.annual_quota,
    )
    .await?;
    let used = count_used_days_in_tx(tx, req.requester_id, req.leave_type_id, year).await?;
    check_quota_sufficiency(true, req.working_day_count, quota, used)
}

async fn lock_and_check_approve_tx(
    tx: &mut Transaction<'_, Postgres>,
    approver_id: Uuid,
    id: Uuid,
) -> Result<(LeaveRequestRow, LeaveTypeRow, Vec<chrono::NaiveDate>), PresenceHttpError> {
    let locked = lock_request_for_update_in_tx(tx, id)
        .await?
        .ok_or_else(|| AppError::not_found("Pengajuan cuti/izin tidak ditemukan"))?;
    if locked.status != LeaveRequestStatus::Pending {
        return Err(AppError::conflict(
            "REQUEST_ALREADY_DECIDED",
            "Pengajuan cuti/izin sudah diputuskan sebelumnya",
        )
        .into());
    }
    if locked.requester_id == approver_id {
        return Err(AppError::forbidden(
            "Tidak dapat menyetujui pengajuan cuti/izin milik sendiri",
        )
        .into());
    }
    let leave_type = find_leave_type(&mut **tx, locked.leave_type_id, false)
        .await?
        .ok_or_else(|| AppError::not_found("Jenis cuti/izin tidak ditemukan"))?;
    let days = find_days_for_request(&mut **tx, locked.id).await?;
    let months = distinct_year_months(&days);
    if attendance_periods::lock_periods_shared_and_check_closed_in_tx(tx, &months).await? {
        return Err(AppError::conflict(
            "PERIOD_CLOSED",
            "Periode presensi pada tanggal pengajuan sudah ditutup",
        )
        .into());
    }
    enforce_quota_in_tx(tx, &locked, &leave_type).await?;
    Ok((locked, leave_type, days))
}

async fn apply_approve_tx(
    state: &PresenceState,
    approver_id: Uuid,
    id: Uuid,
    subject_type: PresenceSubjectType,
) -> Result<(LeaveRequestRow, LeaveTypeRow, Vec<chrono::NaiveDate>), PresenceHttpError> {
    let mut tx = state.pool.begin().await?;
    let (locked, leave_type, days) = lock_and_check_approve_tx(&mut tx, approver_id, id).await?;
    let updated = update_decision_in_tx(
        &mut tx,
        locked.id,
        LeaveRequestStatus::Approved,
        Some(approver_id),
        Some(state.clock.now()),
        None,
    )
    .await?;
    let target_status = PresenceDayStatus::from(leave_type.treatment);
    for &day in &days {
        daily_records::upsert_leave_day_in_tx(
            &mut tx,
            locked.requester_id,
            subject_type,
            day,
            target_status,
            locked.id,
        )
        .await?;
    }
    tx.commit().await?;
    Ok((updated, leave_type, days))
}

pub(crate) async fn execute(
    state: &PresenceState,
    approver_id: Uuid,
    id: Uuid,
) -> Result<LeaveRequestDto, PresenceHttpError> {
    let preloaded = find_request_with_type(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("Pengajuan cuti/izin tidak ditemukan"))?;
    let profiles = state
        .profile_lookup
        .resolve_profiles(&[preloaded.request.requester_id, approver_id])
        .await?;
    let subject_type =
        credentials::find_active_subject_type(&state.pool, preloaded.request.requester_id)
            .await?
            .unwrap_or(PresenceSubjectType::Employee);
    let (updated, leave_type, days) =
        apply_approve_tx(state, approver_id, id, subject_type).await?;
    Ok(build_leave_request_dto(
        updated,
        LeaveTypeSummary::from(&leave_type),
        days,
        &profiles,
    ))
}
