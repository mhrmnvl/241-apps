use platform_core::error::AppError;
use uuid::Uuid;

use super::super::domain::{MAX_SCAN_BATCH_SIZE, sort_batch_scans, validate_scan_code};
use super::super::http::dto::{BatchScanResultDto, RecordBatchScansInput};
use crate::state::PresenceState;

pub(crate) async fn execute(
    state: &PresenceState,
    device_id: Uuid,
    mut input: RecordBatchScansInput,
) -> Result<Vec<BatchScanResultDto>, AppError> {
    if input.scans.len() > MAX_SCAN_BATCH_SIZE {
        return Err(AppError::bad_request_code(
            "BATCH_TOO_LARGE",
            format!("Maksimal {MAX_SCAN_BATCH_SIZE} pemindaian per batch"),
        ));
    }
    if input.scans.is_empty() {
        return Ok(Vec::new());
    }
    for item in &input.scans {
        validate_scan_code(&item.code)?;
    }
    sort_batch_scans(&mut input.scans, |item| item.occurred_at);
    let mut results = Vec::with_capacity(input.scans.len());
    for item in input.scans {
        let client_event_id = item.client_event_id;
        let outcome = super::record_scan::execute(state, device_id, item)
            .await?
            .outcome;
        results.push(BatchScanResultDto {
            client_event_id,
            outcome,
            accepted: true,
        });
    }
    Ok(results)
}
