use service_kit::error::AppError;
use uuid::Uuid;

use super::super::domain::{
    MAX_SCAN_BATCH_SIZE, MAX_SCAN_CODE_LEN, ScanOutcome, sort_batch_scans, validate_scan_code,
};
use super::super::dto::{BatchScanResultDto, RecordBatchScansInput, RecordScanInput};
use super::preflight::{TimestampCheck, check_timestamp_and_period};
use super::{CARD_NOT_REGISTERED_REASON, reject_with};
use crate::state::PresenceState;

async fn record_one(
    state: &PresenceState,
    device_id: Uuid,
    scan: RecordScanInput,
) -> Result<ScanOutcome, AppError> {
    if validate_scan_code(&scan.code).is_ok() {
        let recorded = super::record_scan::execute(state, device_id, scan).await?;
        return Ok(recorded.outcome);
    }
    let event_id = scan.client_event_id;
    let code: String = scan.code.trim().chars().take(MAX_SCAN_CODE_LEN).collect();
    let checked =
        check_timestamp_and_period(state, device_id, &code, event_id, scan.occurred_at).await?;
    let rejected = match checked {
        TimestampCheck::Rejected(dto) => dto,
        TimestampCheck::Valid(occurred_at, _) => {
            reject_with(
                &state.pool,
                (device_id, None, &code, event_id, occurred_at),
                ScanOutcome::RejectedUnknown,
                CARD_NOT_REGISTERED_REASON,
            )
            .await?
        }
    };
    Ok(rejected.outcome)
}

pub(crate) async fn execute(
    state: &PresenceState,
    device_id: Uuid,
    mut input: RecordBatchScansInput,
) -> Result<Vec<BatchScanResultDto>, AppError> {
    if input.scans.len() > MAX_SCAN_BATCH_SIZE {
        return Err(AppError::bad_request("SCAN_BATCH_TOO_LARGE").with("max", MAX_SCAN_BATCH_SIZE));
    }
    if input.scans.is_empty() {
        return Ok(Vec::new());
    }
    sort_batch_scans(&mut input.scans, |item| item.occurred_at);
    let mut results = Vec::with_capacity(input.scans.len());
    for item in input.scans {
        let client_event_id = item.client_event_id;
        let outcome = record_one(state, device_id, item).await?;
        results.push(BatchScanResultDto {
            client_event_id,
            outcome,
            accepted: true,
        });
    }
    Ok(results)
}
