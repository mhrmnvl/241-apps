use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_rooms::domain::{AssignSeatInput, ExamRoomSeat, map_pg_conflict};
use crate::modules::exam_rooms::seat_generate::assert_can_replace_seats;

use super::acquire_xact_lock;

#[derive(sqlx::FromRow)]
pub(crate) struct SeatRow {
    id: Uuid,
    room_id: Uuid,
    event_id: Uuid,
    student_id: Uuid,
    classroom_id: Uuid,
    seat_number: i32,
    allow_late_entry: bool,
    created_at: DateTime<Utc>,
}

impl From<SeatRow> for ExamRoomSeat {
    fn from(r: SeatRow) -> Self {
        Self {
            id: r.id,
            room_id: r.room_id,
            event_id: r.event_id,
            student_id: r.student_id,
            classroom_id: r.classroom_id,
            seat_number: r.seat_number,
            allow_late_entry: r.allow_late_entry,
            created_at: r.created_at,
        }
    }
}

pub(crate) async fn find_seat(
    pool: &PgPool,
    event_id: Uuid,
    student_id: Uuid,
) -> Result<Option<ExamRoomSeat>, ExamError> {
    let row: Option<SeatRow> = sqlx::query_as(
        "SELECT id, room_id, event_id, student_id, classroom_id, seat_number, allow_late_entry, created_at
         FROM exam_room_seats WHERE event_id = $1 AND student_id = $2",
    )
    .bind(event_id)
    .bind(student_id)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(Into::into))
}

pub(crate) async fn list_seats_by_room(
    pool: &PgPool,
    room_id: Uuid,
) -> Result<Vec<ExamRoomSeat>, ExamError> {
    let rows: Vec<SeatRow> = sqlx::query_as(
        "SELECT id, room_id, event_id, student_id, classroom_id, seat_number, allow_late_entry, created_at
         FROM exam_room_seats WHERE room_id = $1
         ORDER BY seat_number ASC, id ASC",
    )
    .bind(room_id)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

pub(crate) async fn list_seats_by_event(
    pool: &PgPool,
    event_id: Uuid,
) -> Result<Vec<ExamRoomSeat>, ExamError> {
    let rows: Vec<SeatRow> = sqlx::query_as(
        "SELECT id, room_id, event_id, student_id, classroom_id, seat_number, allow_late_entry, created_at
         FROM exam_room_seats WHERE event_id = $1
         ORDER BY room_id ASC, seat_number ASC, id ASC",
    )
    .bind(event_id)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

pub(crate) async fn insert_seat_tx(
    conn: &mut PgConnection,
    input: &AssignSeatInput,
) -> Result<ExamRoomSeat, ExamError> {
    let row: SeatRow = sqlx::query_as(
        "INSERT INTO exam_room_seats (room_id, event_id, student_id, classroom_id, seat_number)
         VALUES ($1, $2, $3, $4, $5)
         RETURNING id, room_id, event_id, student_id, classroom_id, seat_number, allow_late_entry, created_at",
    )
    .bind(input.room_id)
    .bind(input.event_id)
    .bind(input.student_id)
    .bind(input.classroom_id)
    .bind(input.seat_number)
    .fetch_one(conn)
    .await
    .map_err(map_pg_conflict)?;
    Ok(row.into())
}

pub(crate) async fn assign_seats_atomic(
    pool: &PgPool,
    event_id: Uuid,
    room_id: Uuid,
    inputs: &[AssignSeatInput],
) -> Result<Vec<ExamRoomSeat>, ExamError> {
    if inputs.is_empty() {
        return Ok(Vec::new());
    }
    let mut tx = pool.begin().await?;
    acquire_xact_lock(&mut tx, &format!("exam:event:seats:{event_id}")).await?;
    let room_info: Option<(String, i32)> =
        sqlx::query_as("SELECT name, capacity FROM exam_rooms WHERE id = $1 FOR UPDATE")
            .bind(room_id)
            .fetch_optional(&mut *tx)
            .await?;
    let Some((room_name, capacity)) = room_info else {
        return Err(ExamError::not_found("Ruangan ujian tidak ditemukan"));
    };
    let taken: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM exam_room_seats WHERE room_id = $1")
        .bind(room_id)
        .fetch_one(&mut *tx)
        .await?;
    let added = i64::try_from(inputs.len()).unwrap_or(i64::MAX);
    if taken.saturating_add(added) > i64::from(capacity) {
        return Err(ExamError::conflict(
            "ROOM_CAPACITY_EXCEEDED",
            format!("Kapasitas {room_name} hanya {capacity} kursi"),
        ));
    }
    let mut created = Vec::with_capacity(inputs.len());
    for input in inputs {
        created.push(insert_seat_tx(&mut tx, input).await?);
    }
    tx.commit().await?;
    Ok(created)
}

pub(crate) async fn replace_seats_checked(
    pool: &PgPool,
    event_id: Uuid,
    room_ids: &[Uuid],
    seats: &[AssignSeatInput],
    replace_existing: bool,
) -> Result<(), ExamError> {
    let mut tx = pool.begin().await?;
    acquire_xact_lock(&mut tx, &format!("exam:event:seats:{event_id}")).await?;
    let existing: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM exam_room_seats WHERE event_id = $1")
            .bind(event_id)
            .fetch_one(&mut *tx)
            .await?;
    assert_can_replace_seats(existing, replace_existing)?;
    sqlx::query("DELETE FROM exam_room_seats WHERE event_id = $1 AND room_id = ANY($2)")
        .bind(event_id)
        .bind(room_ids)
        .execute(&mut *tx)
        .await?;
    for seat in seats {
        insert_seat_tx(&mut tx, seat).await?;
    }
    tx.commit().await?;
    Ok(())
}
