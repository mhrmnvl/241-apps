use jiff::civil::Date;
use platform_core::error::AppError;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::super::domain::{DailyPresenceRow, PresenceDayStatus};
use super::{DAILY_PRESENCE_COLUMNS, DailyPresenceDbRow};
use crate::modules::credentials::PresenceSubjectType;

#[derive(FromRow)]
struct DailyPresenceListDbRow {
    id: Uuid,
    user_id: Uuid,
    subject_type: String,
    date: jiff_sqlx::Date,
    check_in_at: Option<jiff_sqlx::Timestamp>,
    check_out_at: Option<jiff_sqlx::Timestamp>,
    check_in_source: Option<String>,
    check_out_source: Option<String>,
    status: String,
    status_source: String,
    late_minutes: i32,
    early_leave_minutes: i32,
    work_pattern_id: Option<Uuid>,
    leave_request_id: Option<Uuid>,
    note: Option<String>,
    created_at: jiff_sqlx::Timestamp,
    updated_at: jiff_sqlx::Timestamp,
    corrected: bool,
}

impl DailyPresenceListDbRow {
    fn into_pair(self) -> Result<(DailyPresenceRow, bool), AppError> {
        let corrected = self.corrected;
        let db = DailyPresenceDbRow {
            id: self.id,
            user_id: self.user_id,
            subject_type: self.subject_type,
            date: self.date,
            check_in_at: self.check_in_at,
            check_out_at: self.check_out_at,
            check_in_source: self.check_in_source,
            check_out_source: self.check_out_source,
            status: self.status,
            status_source: self.status_source,
            late_minutes: self.late_minutes,
            early_leave_minutes: self.early_leave_minutes,
            work_pattern_id: self.work_pattern_id,
            leave_request_id: self.leave_request_id,
            note: self.note,
            created_at: self.created_at,
            updated_at: self.updated_at,
        };
        Ok((DailyPresenceRow::try_from(db)?, corrected))
    }
}

pub(in crate::modules::daily_records) async fn find_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<DailyPresenceRow>, AppError> {
    let sql = format!(
        "SELECT {DAILY_PRESENCE_COLUMNS} FROM daily_presences WHERE id = $1 AND deleted_at IS NULL"
    );
    let row: Option<DailyPresenceDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await?;
    row.map(DailyPresenceRow::try_from).transpose()
}

pub(in crate::modules::daily_records) async fn find_by_id_for_update_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<Option<DailyPresenceRow>, AppError> {
    let sql = format!(
        "SELECT {DAILY_PRESENCE_COLUMNS} FROM daily_presences \
         WHERE id = $1 AND deleted_at IS NULL FOR UPDATE"
    );
    let row: Option<DailyPresenceDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(&mut **tx)
        .await?;
    row.map(DailyPresenceRow::try_from).transpose()
}

pub(in crate::modules::daily_records) async fn find_by_user_and_date(
    pool: &PgPool,
    user_id: Uuid,
    date: Date,
) -> Result<Option<DailyPresenceRow>, AppError> {
    let sql = format!(
        "SELECT {DAILY_PRESENCE_COLUMNS} FROM daily_presences \
         WHERE user_id = $1 AND date = $2 AND deleted_at IS NULL"
    );
    let row: Option<DailyPresenceDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(user_id)
        .bind(jiff_sqlx::Date::from(date))
        .fetch_optional(pool)
        .await?;
    row.map(DailyPresenceRow::try_from).transpose()
}

pub(in crate::modules::daily_records) async fn find_by_user_and_date_for_update_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    user_id: Uuid,
    date: Date,
) -> Result<Option<DailyPresenceRow>, AppError> {
    let sql = format!(
        "SELECT {DAILY_PRESENCE_COLUMNS} FROM daily_presences \
         WHERE user_id = $1 AND date = $2 AND deleted_at IS NULL FOR UPDATE"
    );
    let row: Option<DailyPresenceDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(user_id)
        .bind(jiff_sqlx::Date::from(date))
        .fetch_optional(&mut **tx)
        .await?;
    row.map(DailyPresenceRow::try_from).transpose()
}

pub(in crate::modules::daily_records) async fn list_by_date_with_corrected(
    pool: &PgPool,
    date: Date,
    subject_type: Option<PresenceSubjectType>,
    user_id: Option<Uuid>,
    status: Option<PresenceDayStatus>,
) -> Result<Vec<(DailyPresenceRow, bool)>, AppError> {
    let rows: Vec<DailyPresenceListDbRow> = sqlx::query_as(
        "SELECT dp.id, dp.user_id, dp.subject_type, dp.date, dp.check_in_at, dp.check_out_at, \
                dp.check_in_source, dp.check_out_source, dp.status, dp.status_source, \
                dp.late_minutes, dp.early_leave_minutes, dp.work_pattern_id, dp.leave_request_id, \
                dp.note, dp.created_at, dp.updated_at, \
                EXISTS(SELECT 1 FROM presence_corrections pc WHERE pc.daily_presence_id = dp.id) AS corrected \
         FROM daily_presences dp \
         WHERE dp.deleted_at IS NULL \
           AND dp.date = $1 \
           AND ($2::text IS NULL OR dp.subject_type = $2) \
           AND ($3::uuid IS NULL OR dp.user_id = $3) \
           AND ($4::text IS NULL OR dp.status = $4) \
         ORDER BY dp.id ASC",
    )
    .bind(jiff_sqlx::Date::from(date))
    .bind(subject_type.map(PresenceSubjectType::as_str))
    .bind(user_id)
    .bind(status.map(PresenceDayStatus::as_str))
    .fetch_all(pool)
    .await?;
    rows.into_iter()
        .map(DailyPresenceListDbRow::into_pair)
        .collect()
}

pub(in crate::modules::daily_records) async fn list_for_user_in_range(
    pool: &PgPool,
    user_id: Uuid,
    first: Date,
    last: Date,
) -> Result<Vec<DailyPresenceRow>, AppError> {
    let sql = format!(
        "SELECT {DAILY_PRESENCE_COLUMNS} FROM daily_presences \
         WHERE user_id = $1 AND deleted_at IS NULL AND date BETWEEN $2 AND $3 \
         ORDER BY date ASC, id ASC"
    );
    let rows: Vec<DailyPresenceDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(user_id)
        .bind(jiff_sqlx::Date::from(first))
        .bind(jiff_sqlx::Date::from(last))
        .fetch_all(pool)
        .await?;
    rows.into_iter().map(DailyPresenceRow::try_from).collect()
}
