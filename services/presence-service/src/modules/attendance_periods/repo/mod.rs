pub(super) mod commands;
pub(super) mod queries;

use chrono::{DateTime, NaiveDate, Utc};
use platform_core::error::AppError;
use sqlx::FromRow;
use uuid::Uuid;

use super::domain::{AttendancePeriodDto, AttendancePeriodStatus, IncompleteRecord};

pub(super) const PERIOD_COLUMNS: &str =
    "id, year, month, status, closed_at, closed_by, created_at, updated_at";
pub(super) const PERIOD_ADVISORY_LOCK_NS: i32 = 7_465_001;

#[derive(FromRow)]
pub(super) struct AttendancePeriodRow {
    pub id: Uuid,
    pub year: i32,
    pub month: i32,
    pub status: String,
    pub closed_at: Option<DateTime<Utc>>,
    pub closed_by: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl TryFrom<AttendancePeriodRow> for AttendancePeriodDto {
    type Error = AppError;

    fn try_from(row: AttendancePeriodRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            year: row.year,
            month: row.month,
            status: AttendancePeriodStatus::parse_db(&row.status)?,
            closed_at: row.closed_at,
            closed_by: row.closed_by,
            created_at: row.created_at,
            updated_at: row.updated_at,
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
    pub first: NaiveDate,
    pub last: NaiveDate,
    pub actor_id: Uuid,
    pub closed_at: DateTime<Utc>,
}

pub(super) enum CloseTxOutcome {
    Closed(AttendancePeriodDto),
    AlreadyClosed,
    Incomplete(IncompletePage),
}
