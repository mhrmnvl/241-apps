pub(super) mod list_clock;
pub(super) mod record_batch;
pub(super) mod record_scan;

use chrono::{DateTime, Datelike, NaiveDate, Utc};
use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use super::domain::{
    DUPLICATE_SCAN_WINDOW_SECONDS, ScanOutcome, is_duplicate_scan, local_date_in_tz,
};
use super::http::dto::{ScanPersonDto, ScanResultDto};
use super::repo::{self, InsertScanParams, InsertScanResult};
use crate::modules::attendance_periods;
use crate::modules::credentials::{self, CredentialStatus, PresenceSubjectType};
use crate::modules::daily_records::{self, ArrivalVerdict};
use crate::shared::clock::{ScanTimeVerdict, resolve_occurred_at};
use crate::state::PresenceState;

pub(super) struct AcceptedHolder {
    pub credential_id: Uuid,
    pub user_id: Uuid,
    pub subject_type: PresenceSubjectType,
    pub person: ScanPersonDto,
}

pub(super) struct Judgement {
    pub arrival: ArrivalVerdict,
    pub early_leave_minutes: i32,
}

pub(super) enum TimestampCheck {
    Valid(DateTime<Utc>, NaiveDate),
    Rejected(ScanResultDto),
}

pub(super) enum ValidatedCredential {
    Rejected(ScanResultDto),
    Accepted(AcceptedHolder),
}

pub(super) async fn replay_existing(
    pool: &PgPool,
    device_id: Uuid,
    client_event_id: Uuid,
) -> Result<ScanResultDto, AppError> {
    let existing = repo::find_by_device_and_event_id(pool, device_id, client_event_id)
        .await?
        .ok_or_else(|| AppError::internal("Data pemindaian replay tidak ditemukan"))?;
    Ok(ScanResultDto::replay(&existing))
}

async fn reject_with(
    pool: &PgPool,
    base: (Uuid, Option<Uuid>, &str, Uuid, DateTime<Utc>),
    outcome: ScanOutcome,
    reason: &str,
) -> Result<ScanResultDto, AppError> {
    let (device_id, credential_id, presented_code, client_event_id, occurred_at) = base;
    let params = InsertScanParams {
        device_id,
        credential_id,
        presented_code,
        client_event_id,
        occurred_at,
        outcome,
        rejection_reason: Some(reason),
    };
    match repo::insert_scan_with(pool, params).await? {
        InsertScanResult::Inserted => Ok(ScanResultDto::rejected(
            outcome,
            reason.to_owned(),
            occurred_at,
        )),
        InsertScanResult::ConflictUnique => replay_existing(pool, device_id, client_event_id).await,
    }
}

pub(super) async fn check_timestamp_and_period(
    state: &PresenceState,
    device_id: Uuid,
    code: &str,
    client_event_id: Uuid,
    claimed: Option<DateTime<Utc>>,
) -> Result<TimestampCheck, AppError> {
    let now = state.clock.now();
    let occurred_at = match resolve_occurred_at(now, claimed) {
        ScanTimeVerdict::Accepted(ts) => ts,
        ScanTimeVerdict::Rejected { reason } => {
            let dto = reject_with(
                &state.pool,
                (device_id, None, code, client_event_id, now),
                ScanOutcome::RejectedStale,
                &reason,
            )
            .await?;
            return Ok(TimestampCheck::Rejected(dto));
        }
    };
    let local_date = local_date_in_tz(occurred_at, state.tz);
    let month_i32 = i32::try_from(local_date.month()).unwrap_or(1);
    if attendance_periods::is_closed(&state.pool, local_date.year(), month_i32).await? {
        let dto = reject_with(
            &state.pool,
            (device_id, None, code, client_event_id, occurred_at),
            ScanOutcome::RejectedStale,
            "Periode presensi bulan ini sudah ditutup",
        )
        .await?;
        return Ok(TimestampCheck::Rejected(dto));
    }
    Ok(TimestampCheck::Valid(occurred_at, local_date))
}

pub(super) async fn resolve_credential_and_person(
    state: &PresenceState,
    device_id: Uuid,
    code: &str,
    client_event_id: Uuid,
    occurred_at: DateTime<Utc>,
) -> Result<ValidatedCredential, AppError> {
    let Some(cred) = credentials::find_by_code(&state.pool, code).await? else {
        let dto = reject_with(
            &state.pool,
            (device_id, None, code, client_event_id, occurred_at),
            ScanOutcome::RejectedUnknown,
            "Kartu tidak terdaftar",
        )
        .await?;
        return Ok(ValidatedCredential::Rejected(dto));
    };
    if cred.status != CredentialStatus::Active {
        let dto = reject_with(
            &state.pool,
            (device_id, Some(cred.id), code, client_event_id, occurred_at),
            ScanOutcome::RejectedRevoked,
            "Kartu sudah dicabut atau diganti",
        )
        .await?;
        return Ok(ValidatedCredential::Rejected(dto));
    }
    let profiles = state
        .profile_lookup
        .resolve_profiles(&[cred.user_id])
        .await?;
    let Some(profile) = profiles.get(&cred.user_id).filter(|p| p.is_active) else {
        let dto = reject_with(
            &state.pool,
            (device_id, Some(cred.id), code, client_event_id, occurred_at),
            ScanOutcome::RejectedInactive,
            "Pemegang kartu tidak aktif atau tidak ditemukan",
        )
        .await?;
        return Ok(ValidatedCredential::Rejected(dto));
    };
    Ok(ValidatedCredential::Accepted(AcceptedHolder {
        credential_id: cred.id,
        user_id: cred.user_id,
        subject_type: cred.subject_type,
        person: ScanPersonDto::from_profile(cred.subject_type, profile),
    }))
}

pub(super) async fn precompute_judgement(
    state: &PresenceState,
    holder: &AcceptedHolder,
    local_date: NaiveDate,
    occurred_at: DateTime<Utc>,
) -> Result<Option<Judgement>, AppError> {
    let recent = repo::find_recent_accepted_near(
        &state.pool,
        holder.credential_id,
        occurred_at,
        DUPLICATE_SCAN_WINDOW_SECONDS,
    )
    .await?;
    if recent.is_some_and(|ts| is_duplicate_scan(occurred_at, ts)) {
        return Ok(None);
    }
    let arrival = daily_records::judge_arrival(
        &state.pool,
        state.tz,
        holder.user_id,
        local_date,
        occurred_at,
    )
    .await?;
    let early_leave_minutes = daily_records::judge_departure(
        &state.pool,
        state.tz,
        holder.user_id,
        local_date,
        occurred_at,
    )
    .await?;
    Ok(Some(Judgement {
        arrival,
        early_leave_minutes,
    }))
}
