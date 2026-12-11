use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_rooms::domain::ExamRoomSupervisor;

#[derive(sqlx::FromRow)]
struct SupervisorRow {
    id: Uuid,
    room_id: Uuid,
    starts_at: DateTime<Utc>,
    ends_at: DateTime<Utc>,
    scheduled_user_id: Option<Uuid>,
    actual_user_id: Option<Uuid>,
    substituted_by_admin_id: Option<Uuid>,
    substitute_reason: Option<String>,
    substituted_at: Option<DateTime<Utc>>,
    created_at: DateTime<Utc>,
}

impl From<SupervisorRow> for ExamRoomSupervisor {
    fn from(r: SupervisorRow) -> Self {
        Self {
            id: r.id,
            room_id: r.room_id,
            starts_at: r.starts_at,
            ends_at: r.ends_at,
            scheduled_user_id: r.scheduled_user_id,
            actual_user_id: r.actual_user_id,
            substituted_by_admin_id: r.substituted_by_admin_id,
            substitute_reason: r.substitute_reason,
            substituted_at: r.substituted_at,
            created_at: r.created_at,
        }
    }
}

pub(crate) async fn find_supervisor_by_id(
    pool: &PgPool,
    slot_id: Uuid,
) -> Result<Option<ExamRoomSupervisor>, ExamError> {
    let row: Option<SupervisorRow> =
        sqlx::query_as("SELECT * FROM exam_room_supervisors WHERE id = $1")
            .bind(slot_id)
            .fetch_optional(pool)
            .await?;
    Ok(row.map(Into::into))
}

pub(crate) async fn find_supervisor_at(
    pool: &PgPool,
    room_id: Uuid,
    at: DateTime<Utc>,
) -> Result<Option<ExamRoomSupervisor>, ExamError> {
    let row: Option<SupervisorRow> = sqlx::query_as(
        "SELECT * FROM exam_room_supervisors
         WHERE room_id = $1 AND starts_at <= $2 AND ends_at > $2
         ORDER BY starts_at ASC, id ASC LIMIT 1",
    )
    .bind(room_id)
    .bind(at)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(Into::into))
}

pub(crate) async fn list_supervisors_at(
    pool: &PgPool,
    room_ids: &[Uuid],
    at: DateTime<Utc>,
) -> Result<Vec<ExamRoomSupervisor>, ExamError> {
    if room_ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows: Vec<SupervisorRow> = sqlx::query_as(
        "SELECT * FROM exam_room_supervisors
         WHERE room_id = ANY($1) AND starts_at <= $2 AND ends_at > $2
         ORDER BY starts_at ASC, id ASC",
    )
    .bind(room_ids)
    .bind(at)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}
