pub(super) mod commands;
pub(super) mod corrections;
pub(super) mod queries;
pub(super) mod recap;

use platform_core::error::AppError;
use sqlx::FromRow;
use uuid::Uuid;

use super::domain::{DailyPresenceRow, PresenceDayStatus, PresenceValueSource};
use crate::modules::credentials::PresenceSubjectType;

pub(in crate::modules::daily_records) const DAILY_PRESENCE_COLUMNS: &str = "id, user_id, subject_type, date, check_in_at, check_out_at, check_in_source, check_out_source, status, status_source, late_minutes, early_leave_minutes, work_pattern_id, leave_request_id, note, created_at, updated_at";

#[derive(FromRow)]
pub(in crate::modules::daily_records) struct DailyPresenceDbRow {
    pub id: Uuid,
    pub user_id: Uuid,
    pub subject_type: String,
    pub date: jiff_sqlx::Date,
    pub check_in_at: Option<jiff_sqlx::Timestamp>,
    pub check_out_at: Option<jiff_sqlx::Timestamp>,
    pub check_in_source: Option<String>,
    pub check_out_source: Option<String>,
    pub status: String,
    pub status_source: String,
    pub late_minutes: i32,
    pub early_leave_minutes: i32,
    pub work_pattern_id: Option<Uuid>,
    pub leave_request_id: Option<Uuid>,
    pub note: Option<String>,
    pub created_at: jiff_sqlx::Timestamp,
    pub updated_at: jiff_sqlx::Timestamp,
}

impl TryFrom<DailyPresenceDbRow> for DailyPresenceRow {
    type Error = AppError;

    fn try_from(row: DailyPresenceDbRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            user_id: row.user_id,
            subject_type: PresenceSubjectType::parse_db(&row.subject_type)?,
            date: row.date.to_jiff(),
            check_in_at: row.check_in_at.map(jiff_sqlx::Timestamp::to_jiff),
            check_out_at: row.check_out_at.map(jiff_sqlx::Timestamp::to_jiff),
            check_in_source: row
                .check_in_source
                .as_deref()
                .map(PresenceValueSource::parse_db)
                .transpose()?,
            check_out_source: row
                .check_out_source
                .as_deref()
                .map(PresenceValueSource::parse_db)
                .transpose()?,
            status: PresenceDayStatus::parse_db(&row.status)?,
            status_source: PresenceValueSource::parse_db(&row.status_source)?,
            late_minutes: row.late_minutes,
            early_leave_minutes: row.early_leave_minutes,
            work_pattern_id: row.work_pattern_id,
            leave_request_id: row.leave_request_id,
            note: row.note,
            created_at: row.created_at.to_jiff(),
            updated_at: row.updated_at.to_jiff(),
        })
    }
}
