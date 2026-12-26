pub(super) mod daily_presence;
pub(super) mod list_clock;
pub(super) mod preflight;
pub(super) mod record_batch;
pub(super) mod record_scan;

use jiff::Timestamp;
use service_kit::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use super::domain::ScanOutcome;
use super::dto::ScanResultDto;
use super::repo::{self, InsertScanParams, InsertScanResult};

pub(super) const CARD_NOT_REGISTERED_REASON: &str = "CARD_NOT_REGISTERED";
pub(super) const PERIOD_CLOSED_REASON: &str = "ATTENDANCE_PERIOD_CLOSED";

pub(super) async fn replay_existing(
    pool: &PgPool,
    device_id: Uuid,
    client_event_id: Uuid,
) -> Result<ScanResultDto, AppError> {
    let existing = repo::find_by_device_and_event_id(pool, device_id, client_event_id)
        .await?
        .ok_or_else(|| AppError::internal("replayed scan not found"))?;
    Ok(ScanResultDto::replay(&existing))
}

pub(super) async fn reject_with(
    pool: &PgPool,
    base: (Uuid, Option<Uuid>, &str, Uuid, Timestamp),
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
