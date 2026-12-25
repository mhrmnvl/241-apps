pub(super) mod commands;
pub(super) mod queries;

use jiff::Timestamp;
use jiff::civil::Date;
use platform_core::error::AppError;
use sqlx::FromRow;
use uuid::Uuid;

use super::domain::{AttendancePeriodDto, AttendancePeriodStatus, IncompleteRecord};

pub(super) const PERIOD_COLUMNS: &str =
    "id, year, month, status, closed_at, closed_by_id, created_at, updated_at";
pub(super) const PERIOD_ADVISORY_LOCK_NS: i32 = 7_465_001;

#[derive(FromRow)]
pub(super) struct AttendancePeriodRow {
    pub id: Uuid,
    pub year: i32,
    pub month: i32,
    pub status: String,
    pub closed_at: Option<jiff_sqlx::Timestamp>,
    pub closed_by_id: Option<Uuid>,
    pub created_at: jiff_sqlx::Timestamp,
    pub updated_at: jiff_sqlx::Timestamp,
}

impl TryFrom<AttendancePeriodRow> for AttendancePeriodDto {
    type Error = AppError;

    fn try_from(row: AttendancePeriodRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            year: row.year,
            month: row.month,
            status: AttendancePeriodStatus::parse_db(&row.status)?,
            closed_at: row.closed_at.map(jiff_sqlx::Timestamp::to_jiff),
            closed_by_id: row.closed_by_id,
            created_at: row.created_at.to_jiff(),
            updated_at: row.updated_at.to_jiff(),
        })
    }
}

pub(super) struct IncompletePage {
    pub sample: Vec<IncompleteRecord>,
    pub total: i64,
}

pub(super) struct ClosePeriodParams {
    pub year: i32,
    pub month: i32,
    pub first: Date,
    pub last: Date,
    pub actor_id: Uuid,
    pub closed_at: Timestamp,
    pub working_days: i32,
}

pub(super) enum CloseTxOutcome {
    Closed(AttendancePeriodDto),
    AlreadyClosed,
    Incomplete(IncompletePage),
}
