use std::collections::BTreeSet;

use jiff::Timestamp;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::error::ExamError;

use super::acquire_xact_lock;

async fn seed_room_windows_tx(
    conn: &mut PgConnection,
    room_id: Uuid,
    windows: &BTreeSet<(Timestamp, Timestamp)>,
) -> Result<(usize, usize), ExamError> {
    let existing_rows: Vec<(jiff_sqlx::Timestamp, jiff_sqlx::Timestamp)> =
        sqlx::query_as("SELECT starts_at, ends_at FROM exam_room_supervisors WHERE room_id = $1")
            .bind(room_id)
            .fetch_all(&mut *conn)
            .await?;
    let existing: BTreeSet<(Timestamp, Timestamp)> = existing_rows
        .into_iter()
        .map(|(s, e)| (s.to_jiff(), e.to_jiff()))
        .collect();
    let (mut created, mut skipped) = (0_usize, 0_usize);
    for &(starts_at, ends_at) in windows {
        if existing.contains(&(starts_at, ends_at)) {
            skipped += 1;
            continue;
        }
        sqlx::query(
            "INSERT INTO exam_room_supervisors (room_id, starts_at, ends_at, scheduled_user_id, actual_user_id)
             VALUES ($1, $2, $3, NULL, NULL)",
        )
        .bind(room_id)
        .bind(jiff_sqlx::Timestamp::from(starts_at))
        .bind(jiff_sqlx::Timestamp::from(ends_at))
        .execute(&mut *conn)
        .await?;
        created += 1;
    }
    Ok((created, skipped))
}

pub(crate) async fn generate_room_slots_atomic(
    pool: &PgPool,
    event_id: Uuid,
) -> Result<(usize, usize), ExamError> {
    let mut tx = pool.begin().await?;
    acquire_xact_lock(&mut tx, &format!("exam:event:slots:{event_id}")).await?;
    let exists: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM exam_events WHERE id = $1)")
        .bind(event_id)
        .fetch_one(&mut *tx)
        .await?;
    if !exists {
        return Err(ExamError::not_found("Acara ujian tidak ditemukan"));
    }
    let room_ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM exam_rooms WHERE event_id = $1 ORDER BY code ASC, id ASC",
    )
    .bind(event_id)
    .fetch_all(&mut *tx)
    .await?;
    let window_rows: Vec<(jiff_sqlx::Timestamp, jiff_sqlx::Timestamp)> = sqlx::query_as(
        "SELECT starts_at, ends_at FROM exam_activities WHERE event_id = $1 ORDER BY starts_at ASC, id ASC",
    )
    .bind(event_id)
    .fetch_all(&mut *tx)
    .await?;
    let windows: BTreeSet<(Timestamp, Timestamp)> = window_rows
        .into_iter()
        .map(|(s, e)| (s.to_jiff(), e.to_jiff()))
        .collect();
    let (mut created, mut skipped) = (0_usize, 0_usize);
    for room_id in room_ids {
        let (c, s) = seed_room_windows_tx(&mut tx, room_id, &windows).await?;
        created += c;
        skipped += s;
    }
    tx.commit().await?;
    Ok((created, skipped))
}
