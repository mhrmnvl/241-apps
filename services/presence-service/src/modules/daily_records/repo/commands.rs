use jiff::Timestamp;
use jiff::civil::Date;
use platform_core::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use super::super::domain::{
    DailyPresenceRow, PatchPlan, PresenceDayStatus, PresenceValueSource, UpsertScanCheckInInput,
};
use super::{DAILY_PRESENCE_COLUMNS, DailyPresenceDbRow, corrections};
use crate::modules::credentials::PresenceSubjectType;

pub(in crate::modules::daily_records) struct InsertManualParams {
    pub user_id: Uuid,
    pub subject_type: PresenceSubjectType,
    pub date: Date,
    pub status: PresenceDayStatus,
    pub check_in_at: Option<Timestamp>,
    pub check_out_at: Option<Timestamp>,
    pub work_pattern_id: Option<Uuid>,
    pub note: Option<String>,
}

fn map_manual_insert_error(err: sqlx::Error) -> AppError {
    if let sqlx::Error::Database(ref db_err) = err
        && db_err.code().as_deref() == Some("23505")
    {
        return AppError::conflict(
            "DUPLICATE_DAILY_PRESENCE",
            "Catatan presensi harian untuk pengguna dan tanggal ini sudah ada",
        );
    }
    AppError::from(err)
}

pub(in crate::modules::daily_records) async fn insert_manual_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    params: InsertManualParams,
) -> Result<DailyPresenceRow, AppError> {
    let check_in_source = params
        .check_in_at
        .map(|_| PresenceValueSource::Manual.as_str());
    let check_out_source = params
        .check_out_at
        .map(|_| PresenceValueSource::Manual.as_str());
    let sql = format!(
        "INSERT INTO daily_presences \
         (user_id, subject_type, date, check_in_at, check_out_at, check_in_source, \
          check_out_source, status, status_source, late_minutes, early_leave_minutes, \
          work_pattern_id, note) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, 'MANUAL', 0, 0, $9, $10) \
         RETURNING {DAILY_PRESENCE_COLUMNS}"
    );
    let row: DailyPresenceDbRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(params.user_id)
        .bind(params.subject_type.as_str())
        .bind(jiff_sqlx::Date::from(params.date))
        .bind((params.check_in_at).map(jiff_sqlx::Timestamp::from))
        .bind((params.check_out_at).map(jiff_sqlx::Timestamp::from))
        .bind(check_in_source)
        .bind(check_out_source)
        .bind(params.status.as_str())
        .bind(params.work_pattern_id)
        .bind(params.note)
        .fetch_one(&mut **tx)
        .await
        .map_err(map_manual_insert_error)?;
    DailyPresenceRow::try_from(row)
}

pub(in crate::modules::daily_records) async fn apply_patch_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    plan: &PatchPlan,
    reason: &str,
    actor_id: Uuid,
) -> Result<DailyPresenceRow, AppError> {
    let sql = format!(
        "UPDATE daily_presences \
         SET check_in_at = $2, check_out_at = $3, check_in_source = $4, check_out_source = $5, \
             status = $6, status_source = $7, late_minutes = $8, early_leave_minutes = $9, \
             note = $10, updated_at = now() \
         WHERE id = $1 AND deleted_at IS NULL \
         RETURNING {DAILY_PRESENCE_COLUMNS}"
    );
    let updated: DailyPresenceDbRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind((plan.check_in_at).map(jiff_sqlx::Timestamp::from))
        .bind((plan.check_out_at).map(jiff_sqlx::Timestamp::from))
        .bind(plan.check_in_source.map(PresenceValueSource::as_str))
        .bind(plan.check_out_source.map(PresenceValueSource::as_str))
        .bind(plan.status.as_str())
        .bind(plan.status_source.as_str())
        .bind(plan.late_minutes)
        .bind(plan.early_leave_minutes)
        .bind(&plan.note)
        .fetch_one(&mut **tx)
        .await?;
    corrections::insert_corrections_in_tx(tx, id, actor_id, reason, &plan.changes).await?;
    DailyPresenceRow::try_from(updated)
}

pub(in crate::modules::daily_records) async fn upsert_scan_check_in_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    input: UpsertScanCheckInInput,
) -> Result<DailyPresenceRow, AppError> {
    let sql = format!(
        "INSERT INTO daily_presences \
         (user_id, subject_type, date, check_in_at, check_in_source, status, \
          status_source, late_minutes, work_pattern_id) \
         VALUES ($1, $2, $3, $4, 'SCAN', $5, 'SCAN', $6, $7) \
         ON CONFLICT (user_id, date) WHERE deleted_at IS NULL DO UPDATE \
         SET check_in_at = EXCLUDED.check_in_at, \
             check_in_source = 'SCAN', \
             work_pattern_id = EXCLUDED.work_pattern_id, \
             status = CASE \
                 WHEN daily_presences.leave_request_id IS NOT NULL THEN daily_presences.status \
                 ELSE EXCLUDED.status \
             END, \
             status_source = CASE \
                 WHEN daily_presences.leave_request_id IS NOT NULL THEN daily_presences.status_source \
                 ELSE 'SCAN' \
             END, \
             late_minutes = CASE \
                 WHEN daily_presences.leave_request_id IS NOT NULL THEN daily_presences.late_minutes \
                 ELSE EXCLUDED.late_minutes \
             END, \
             updated_at = now() \
         RETURNING {DAILY_PRESENCE_COLUMNS}"
    );
    let row: DailyPresenceDbRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(input.user_id)
        .bind(input.subject_type.as_str())
        .bind(jiff_sqlx::Date::from(input.date))
        .bind(jiff_sqlx::Timestamp::from(input.check_in_at))
        .bind(input.status.as_str())
        .bind(input.late_minutes)
        .bind(input.work_pattern_id)
        .fetch_one(&mut **tx)
        .await?;
    DailyPresenceRow::try_from(row)
}

pub(in crate::modules::daily_records) async fn record_scan_check_out_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    check_out_at: Timestamp,
    early_leave_minutes: i32,
) -> Result<DailyPresenceRow, AppError> {
    let sql = format!(
        "UPDATE daily_presences \
         SET check_out_at = $2, check_out_source = 'SCAN', early_leave_minutes = $3, \
             updated_at = now() \
         WHERE id = $1 AND deleted_at IS NULL \
         RETURNING {DAILY_PRESENCE_COLUMNS}"
    );
    let row: Option<DailyPresenceDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(jiff_sqlx::Timestamp::from(check_out_at))
        .bind(early_leave_minutes)
        .fetch_optional(&mut **tx)
        .await?;
    let found =
        row.ok_or_else(|| AppError::not_found("Catatan presensi harian tidak ditemukan"))?;
    DailyPresenceRow::try_from(found)
}

pub(in crate::modules::daily_records) async fn upsert_leave_day_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    user_id: Uuid,
    subject_type: PresenceSubjectType,
    date: Date,
    status: PresenceDayStatus,
    leave_request_id: Uuid,
) -> Result<(), AppError> {
    sqlx::query(
        "INSERT INTO daily_presences \
         (user_id, subject_type, date, status, status_source, leave_request_id, \
          late_minutes, early_leave_minutes) \
         VALUES ($1, $2, $3, $4, 'MANUAL', $5, 0, 0) \
         ON CONFLICT (user_id, date) WHERE deleted_at IS NULL DO UPDATE \
         SET status = EXCLUDED.status, \
             status_source = 'MANUAL', \
             leave_request_id = EXCLUDED.leave_request_id, \
             late_minutes = 0, \
             early_leave_minutes = 0, \
             updated_at = now()",
    )
    .bind(user_id)
    .bind(subject_type.as_str())
    .bind(jiff_sqlx::Date::from(date))
    .bind(status.as_str())
    .bind(leave_request_id)
    .execute(&mut **tx)
    .await?;
    Ok(())
}
