use chrono::{DateTime, NaiveDate, Utc};
use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::super::domain::{
    DUPLICATE_SCAN_WINDOW_SECONDS, ScanOutcome, is_duplicate_scan, validate_scan_code,
};
use super::super::http::dto::{RecordScanInput, ScanResultDto};
use super::super::repo::{self, InsertScanParams, InsertScanResult};
use super::{
    AcceptedHolder, Judgement, TimestampCheck, ValidatedCredential, check_timestamp_and_period,
    precompute_judgement, replay_existing, resolve_credential_and_person,
};
use crate::modules::daily_records::{
    UpsertScanCheckInInput, find_by_user_and_date_for_update_in_tx, record_scan_check_out_in_tx,
    upsert_scan_check_in_in_tx,
};
use crate::modules::devices;
use crate::state::PresenceState;

struct CommitCtx<'a> {
    device_id: Uuid,
    holder: AcceptedHolder,
    code: &'a str,
    client_event_id: Uuid,
    occurred_at: DateTime<Utc>,
    local_date: NaiveDate,
}

enum ScanCommitment {
    Replayed(ScanResultDto),
    Committed(ScanResultDto),
}

async fn apply_daily_presence_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    ctx: &CommitCtx<'_>,
    judgement: Judgement,
) -> Result<ScanResultDto, AppError> {
    let existing =
        find_by_user_and_date_for_update_in_tx(tx, ctx.holder.user_id, ctx.local_date).await?;
    if let Some(ref row) = existing
        && row.check_in_at.is_some()
    {
        let updated =
            record_scan_check_out_in_tx(tx, row.id, ctx.occurred_at, judgement.early_leave_minutes)
                .await?;
        return Ok(ScanResultDto::accepted_check_out(
            ctx.holder.person.clone(),
            &updated,
            ctx.occurred_at,
        ));
    }
    let leave_conflict = existing
        .as_ref()
        .is_some_and(|r| r.leave_request_id.is_some());
    let input = UpsertScanCheckInInput {
        user_id: ctx.holder.user_id,
        subject_type: ctx.holder.subject_type,
        date: ctx.local_date,
        check_in_at: ctx.occurred_at,
        status: judgement.arrival.status,
        late_minutes: judgement.arrival.late_minutes,
        work_pattern_id: judgement.arrival.work_pattern_id,
    };
    let updated = upsert_scan_check_in_in_tx(tx, input).await?;
    Ok(ScanResultDto::accepted_check_in(
        ctx.holder.person.clone(),
        &updated,
        leave_conflict,
        ctx.occurred_at,
    ))
}

async fn insert_tx_scan(
    tx: &mut Transaction<'_, Postgres>,
    ctx: &CommitCtx<'_>,
    outcome: ScanOutcome,
) -> Result<bool, AppError> {
    let params = InsertScanParams {
        device_id: ctx.device_id,
        credential_id: Some(ctx.holder.credential_id),
        presented_code: ctx.code,
        client_event_id: ctx.client_event_id,
        occurred_at: ctx.occurred_at,
        outcome,
        rejection_reason: None,
    };
    let res = repo::insert_scan_with(&mut **tx, params).await?;
    Ok(matches!(res, InsertScanResult::ConflictUnique))
}

async fn rollback_and_replay(
    tx: Transaction<'_, Postgres>,
    pool: &PgPool,
    ctx: &CommitCtx<'_>,
) -> Result<ScanCommitment, AppError> {
    tx.rollback().await?;
    let dto = replay_existing(pool, ctx.device_id, ctx.client_event_id).await?;
    Ok(ScanCommitment::Replayed(dto))
}

async fn commit_in_tx(
    state: &PresenceState,
    ctx: CommitCtx<'_>,
    judgement: Option<Judgement>,
) -> Result<ScanCommitment, AppError> {
    let mut tx = state.pool.begin().await?;
    repo::lock_credential_in_tx(&mut *tx, ctx.holder.credential_id).await?;
    let recent = repo::find_recent_accepted_near(
        &mut *tx,
        ctx.holder.credential_id,
        ctx.occurred_at,
        DUPLICATE_SCAN_WINDOW_SECONDS,
    )
    .await?;
    if recent.is_some_and(|ts| is_duplicate_scan(ctx.occurred_at, ts)) {
        if insert_tx_scan(&mut tx, &ctx, ScanOutcome::Duplicate).await? {
            return rollback_and_replay(tx, &state.pool, &ctx).await;
        }
        tx.commit().await?;
        let dto = ScanResultDto::duplicate(ctx.holder.person, ctx.occurred_at);
        return Ok(ScanCommitment::Committed(dto));
    }
    let Some(ready) = judgement else {
        tx.rollback().await?;
        return Err(AppError::internal(
            "Penilaian kedatangan/kepulangan tidak tersedia",
        ));
    };
    if insert_tx_scan(&mut tx, &ctx, ScanOutcome::Accepted).await? {
        return rollback_and_replay(tx, &state.pool, &ctx).await;
    }
    let result = apply_daily_presence_in_tx(&mut tx, &ctx, ready).await?;
    tx.commit().await?;
    Ok(ScanCommitment::Committed(result))
}

async fn commit_and_heartbeat(
    state: &PresenceState,
    ctx: CommitCtx<'_>,
    judgement: Option<Judgement>,
) -> Result<ScanResultDto, AppError> {
    let device_id = ctx.device_id;
    let occurred_at = ctx.occurred_at;
    match commit_in_tx(state, ctx, judgement).await? {
        ScanCommitment::Replayed(dto) => Ok(dto),
        ScanCommitment::Committed(dto) => {
            if let Err(err) = devices::touch_last_seen(&state.pool, device_id, occurred_at).await {
                tracing::warn!(device_id = %device_id, error = %err, "Gagal memperbarui last_seen_at perangkat");
            }
            Ok(dto)
        }
    }
}

pub(crate) async fn execute(
    state: &PresenceState,
    device_id: Uuid,
    input: RecordScanInput,
) -> Result<ScanResultDto, AppError> {
    let _ = input.clock_anchor_id;
    let code = validate_scan_code(&input.code)?;
    if let Some(existing) =
        repo::find_by_device_and_event_id(&state.pool, device_id, input.client_event_id).await?
    {
        return Ok(ScanResultDto::replay(&existing));
    }
    let event_id = input.client_event_id;
    let ts_check =
        check_timestamp_and_period(state, device_id, &code, event_id, input.occurred_at).await?;
    let (occurred_at, local_date) = match ts_check {
        TimestampCheck::Valid(ts, date) => (ts, date),
        TimestampCheck::Rejected(dto) => return Ok(dto),
    };
    let cred_check =
        resolve_credential_and_person(state, device_id, &code, event_id, occurred_at).await?;
    let holder = match cred_check {
        ValidatedCredential::Rejected(dto) => return Ok(dto),
        ValidatedCredential::Accepted(holder) => holder,
    };
    let judgement = precompute_judgement(state, &holder, local_date, occurred_at).await?;
    let ctx = CommitCtx {
        device_id,
        holder,
        code: &code,
        client_event_id: event_id,
        occurred_at,
        local_date,
    };
    commit_and_heartbeat(state, ctx, judgement).await
}
