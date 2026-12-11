use std::collections::HashMap;

use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::error::ExamError;

#[derive(Debug, Clone, FromRow)]
pub(crate) struct EventRoomRow {
    pub(crate) id: Uuid,
    pub(crate) name: String,
    pub(crate) technician_user_id: Option<Uuid>,
}

#[derive(Debug, Clone, FromRow)]
pub(crate) struct EventSeatRow {
    #[sqlx(rename = "room_id")]
    pub(crate) room: Uuid,
    #[sqlx(rename = "student_id")]
    pub(crate) student: Uuid,
    #[sqlx(rename = "classroom_id")]
    pub(crate) classroom: Uuid,
}

#[derive(Debug, Clone, FromRow)]
pub(crate) struct EventSupervisorRow {
    pub(crate) room_id: Uuid,
    pub(crate) starts_at: DateTime<Utc>,
    pub(crate) ends_at: DateTime<Utc>,
    pub(crate) scheduled_user_id: Option<Uuid>,
    pub(crate) actual_user_id: Option<Uuid>,
}

#[derive(Debug, Clone)]
pub(crate) struct EventRoomsSnapshot {
    pub(crate) rooms: Vec<EventRoomRow>,
    pub(crate) seats: Vec<EventSeatRow>,
    pub(crate) supervisors: HashMap<Uuid, Vec<EventSupervisorRow>>,
}

pub(crate) async fn load_event_rooms(
    pool: &PgPool,
    event_id: Uuid,
) -> Result<EventRoomsSnapshot, ExamError> {
    let rooms: Vec<EventRoomRow> = sqlx::query_as(
        "SELECT id, name, technician_user_id FROM exam_rooms
         WHERE event_id = $1 ORDER BY code ASC, id ASC",
    )
    .bind(event_id)
    .fetch_all(pool)
    .await?;
    let seats: Vec<EventSeatRow> = sqlx::query_as(
        "SELECT room_id, student_id, classroom_id FROM exam_room_seats WHERE event_id = $1",
    )
    .bind(event_id)
    .fetch_all(pool)
    .await?;
    let room_ids: Vec<Uuid> = rooms.iter().map(|r| r.id).collect();
    let mut supervisors: HashMap<Uuid, Vec<EventSupervisorRow>> = HashMap::new();
    if !room_ids.is_empty() {
        let slots: Vec<EventSupervisorRow> = sqlx::query_as(
            "SELECT room_id, starts_at, ends_at, scheduled_user_id, actual_user_id
             FROM exam_room_supervisors WHERE room_id = ANY($1)",
        )
        .bind(&room_ids)
        .fetch_all(pool)
        .await?;
        for slot in slots {
            supervisors.entry(slot.room_id).or_default().push(slot);
        }
    }
    Ok(EventRoomsSnapshot {
        rooms,
        seats,
        supervisors,
    })
}
