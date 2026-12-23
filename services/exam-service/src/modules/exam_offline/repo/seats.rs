use std::collections::HashMap;

use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;


#[derive(Debug, Clone, sqlx::FromRow)]
pub(crate) struct SeatedStudent {
    #[sqlx(rename = "event_id")]
    pub(crate) event: Uuid,
    #[sqlx(rename = "classroom_id")]
    pub(crate) classroom: Uuid,
    #[sqlx(rename = "student_id")]
    pub(crate) student: Uuid,
}

pub(crate) async fn list_seats_by_event(
    pool: &PgPool,
    event_id: Uuid,
) -> Result<Vec<SeatedStudent>, AppError> {
    let rows: Vec<SeatedStudent> = sqlx::query_as(
        "SELECT event_id, classroom_id, student_id
         FROM exam_room_seats
         WHERE event_id = $1
         ORDER BY room_id ASC, seat_number ASC, id ASC",
    )
    .bind(event_id)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub(crate) async fn list_seats_by_events(
    pool: &PgPool,
    event_ids: &[Uuid],
) -> Result<HashMap<Uuid, Vec<SeatedStudent>>, AppError> {
    if event_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let rows: Vec<SeatedStudent> = sqlx::query_as(
        "SELECT event_id, classroom_id, student_id
         FROM exam_room_seats
         WHERE event_id = ANY($1)
         ORDER BY event_id ASC, room_id ASC, seat_number ASC, id ASC",
    )
    .bind(event_ids)
    .fetch_all(pool)
    .await?;
    let mut map: HashMap<Uuid, Vec<SeatedStudent>> = HashMap::new();
    for row in rows {
        map.entry(row.event).or_default().push(row);
    }
    Ok(map)
}
