pub(crate) mod publications;
pub(crate) mod results;
pub(crate) mod seats;

use std::str::FromStr;

use chrono::{DateTime, Utc};
use sqlx::FromRow;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_offline::domain::{OfflinePublicationStatus, OfflineResult};

pub(crate) const RESULT_COLS: &str = "id, schedule_id, student_id, raw_score, note, entered_by_id,
    entered_at, updated_at, publication_status, publication_attempts, publication_error,
    last_attempt_at, sent_at";

#[derive(FromRow)]
pub(crate) struct OfflineResultRow {
    id: Uuid,
    schedule_id: Uuid,
    student_id: Uuid,
    raw_score: Option<f64>,
    note: String,
    entered_by_id: Uuid,
    entered_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    publication_status: Option<String>,
    publication_attempts: i32,
    publication_error: Option<String>,
    last_attempt_at: Option<DateTime<Utc>>,
    sent_at: Option<DateTime<Utc>>,
}

impl TryFrom<OfflineResultRow> for OfflineResult {
    type Error = ExamError;

    fn try_from(r: OfflineResultRow) -> Result<Self, Self::Error> {
        let publication_status = r
            .publication_status
            .as_deref()
            .map(OfflinePublicationStatus::from_str)
            .transpose()?;
        Ok(Self {
            id: r.id,
            schedule_id: r.schedule_id,
            student_id: r.student_id,
            raw_score: r.raw_score,
            note: r.note,
            entered_by_id: r.entered_by_id,
            entered_at: r.entered_at,
            updated_at: r.updated_at,
            publication_status,
            publication_attempts: r.publication_attempts,
            publication_error: r.publication_error,
            last_attempt_at: r.last_attempt_at,
            sent_at: r.sent_at,
        })
    }
}
