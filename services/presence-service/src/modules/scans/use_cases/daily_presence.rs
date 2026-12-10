use chrono::{DateTime, NaiveDate, Utc};
use platform_core::error::AppError;
use sqlx::{Postgres, Transaction};

use super::super::http::dto::ScanResultDto;
use super::preflight::{AcceptedHolder, Judgement};
use crate::modules::daily_records::{
    UpsertScanCheckInInput, find_by_user_and_date_for_update_in_tx, record_scan_check_out_in_tx,
    upsert_scan_check_in_in_tx,
};

pub(super) async fn apply_daily_presence_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    holder: &AcceptedHolder,
    occurred_at: DateTime<Utc>,
    local_date: NaiveDate,
    judgement: Judgement,
) -> Result<ScanResultDto, AppError> {
    let existing = find_by_user_and_date_for_update_in_tx(tx, holder.user_id, local_date).await?;
    if let Some(ref row) = existing
        && row.check_in_at.is_some()
    {
        let updated =
            record_scan_check_out_in_tx(tx, row.id, occurred_at, judgement.early_leave_minutes)
                .await?;
        return Ok(ScanResultDto::accepted_check_out(
            holder.person.clone(),
            &updated,
            occurred_at,
        ));
    }
    let leave_conflict = existing
        .as_ref()
        .is_some_and(|r| r.leave_request_id.is_some());
    let input = UpsertScanCheckInInput {
        user_id: holder.user_id,
        subject_type: holder.subject_type,
        date: local_date,
        check_in_at: occurred_at,
        status: judgement.arrival.status,
        late_minutes: judgement.arrival.late_minutes,
        work_pattern_id: judgement.arrival.work_pattern_id,
    };
    let updated = upsert_scan_check_in_in_tx(tx, input).await?;
    Ok(ScanResultDto::accepted_check_in(
        holder.person.clone(),
        &updated,
        leave_conflict,
        occurred_at,
    ))
}
