use std::collections::HashMap;
use std::str::FromStr;

use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::exam_activities::{ExamDeliveryMode, ExamOfflineKind};
use crate::modules::exam_rooms::domain::ExamRoomSeat;
use crate::modules::exam_rooms::domain::monitor::ExamRoomActivityRef;

use super::seats::SeatRow;

#[derive(sqlx::FromRow)]
struct ActivityRefRow {
    id: Uuid,
    event_id: Uuid,
    grade_id: Uuid,
    subject_id: Uuid,
    starts_at: jiff_sqlx::Timestamp,
    ends_at: jiff_sqlx::Timestamp,
    delivery_mode: String,
    offline_kind: Option<String>,
}

pub(crate) async fn count_seats_by_rooms(
    pool: &PgPool,
    room_ids: &[Uuid],
) -> Result<HashMap<Uuid, i64>, AppError> {
    if room_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let rows: Vec<(Uuid, i64)> = sqlx::query_as(
        "SELECT room_id, COUNT(*) FROM exam_room_seats
         WHERE room_id = ANY($1) GROUP BY room_id",
    )
    .bind(room_ids)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().collect())
}

pub(crate) async fn list_seats_for_rooms(
    pool: &PgPool,
    room_ids: &[Uuid],
) -> Result<Vec<ExamRoomSeat>, AppError> {
    if room_ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows: Vec<SeatRow> = sqlx::query_as(
        "SELECT id, room_id, event_id, student_id, classroom_id, seat_number, allow_late_entry, created_at
         FROM exam_room_seats WHERE room_id = ANY($1)
         ORDER BY room_id ASC, seat_number ASC, id ASC",
    )
    .bind(room_ids)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

pub(crate) async fn list_activities_by_event(
    pool: &PgPool,
    event_id: Uuid,
) -> Result<Vec<ExamRoomActivityRef>, AppError> {
    let rows: Vec<ActivityRefRow> = sqlx::query_as(
        "SELECT id, event_id, grade_id, subject_id, starts_at, ends_at, delivery_mode, offline_kind
         FROM exam_activities WHERE event_id = $1 ORDER BY starts_at ASC, id ASC",
    )
    .bind(event_id)
    .fetch_all(pool)
    .await?;
    rows.into_iter()
        .map(|r| {
            let delivery_mode = ExamDeliveryMode::from_str(&r.delivery_mode)?;
            let offline_kind = r
                .offline_kind
                .as_deref()
                .map(ExamOfflineKind::from_str)
                .transpose()?;
            Ok(ExamRoomActivityRef {
                id: r.id,
                event_id: r.event_id,
                grade_id: r.grade_id,
                subject_id: r.subject_id,
                starts_at: r.starts_at.to_jiff(),
                ends_at: r.ends_at.to_jiff(),
                delivery_mode,
                offline_kind,
            })
        })
        .collect()
}

pub(crate) async fn count_questions_by_packages(
    pool: &PgPool,
    package_ids: &[Uuid],
) -> Result<HashMap<Uuid, i32>, AppError> {
    if package_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let rows: Vec<(Uuid, i64)> = sqlx::query_as(
        "SELECT package_id, COUNT(*) FROM exam_package_items
         WHERE package_id = ANY($1) GROUP BY package_id",
    )
    .bind(package_ids)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(pid, c)| (pid, i32::try_from(c).unwrap_or(i32::MAX)))
        .collect())
}
