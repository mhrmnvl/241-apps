use service_kit::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use super::errors::map_pg_conflict;
use crate::modules::exam_rooms::domain::{
    ExamEventStatus, ExamRoom, ExamRoomEdit, NewExamRoom, NewExamSessionAuditLog, event_status_str,
};

use super::audit::insert_audit_tx;

#[derive(sqlx::FromRow)]
struct RoomRow {
    id: Uuid,
    event_id: Uuid,
    code: String,
    name: String,
    building: Option<String>,
    capacity: i32,
    technician_user_id: Option<Uuid>,
    token_rotation: i32,
    created_at: jiff_sqlx::Timestamp,
    updated_at: jiff_sqlx::Timestamp,
}

impl From<RoomRow> for ExamRoom {
    fn from(row: RoomRow) -> Self {
        Self {
            id: row.id,
            event_id: row.event_id,
            code: row.code,
            name: row.name,
            building: row.building,
            capacity: row.capacity,
            technician_user_id: row.technician_user_id,
            token_rotation: row.token_rotation,
            created_at: row.created_at.to_jiff(),
            updated_at: row.updated_at.to_jiff(),
        }
    }
}

pub(crate) async fn create_room(pool: &PgPool, input: &NewExamRoom) -> Result<ExamRoom, AppError> {
    let row: RoomRow = sqlx::query_as(
        "INSERT INTO exam_rooms (event_id, code, name, building, capacity, technician_user_id)
         VALUES ($1, $2, $3, $4, $5, $6)
         RETURNING id, event_id, code, name, building, capacity, technician_user_id,
                   token_rotation, created_at, updated_at",
    )
    .bind(input.event_id)
    .bind(&input.code)
    .bind(&input.name)
    .bind(&input.building)
    .bind(input.capacity)
    .bind(input.technician_user_id)
    .fetch_one(pool)
    .await
    .map_err(map_pg_conflict)?;
    Ok(row.into())
}

pub(crate) async fn update_room(
    pool: &PgPool,
    id: Uuid,
    edit: &ExamRoomEdit,
) -> Result<Option<ExamRoom>, AppError> {
    let mut tx = pool.begin().await?;
    let current: Option<RoomRow> = sqlx::query_as(
        "SELECT id, event_id, code, name, building, capacity, technician_user_id,
                token_rotation, created_at, updated_at
         FROM exam_rooms WHERE id = $1 FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some(cur) = current else {
        return Ok(None);
    };
    let next_building = edit.building.clone().unwrap_or(cur.building);
    let next_tech = edit.technician_user_id.unwrap_or(cur.technician_user_id);
    let updated: RoomRow = sqlx::query_as(
        "UPDATE exam_rooms
         SET code = $2, name = $3, building = $4, capacity = $5,
             technician_user_id = $6, updated_at = now()
         WHERE id = $1
         RETURNING id, event_id, code, name, building, capacity, technician_user_id,
                   token_rotation, created_at, updated_at",
    )
    .bind(id)
    .bind(edit.code.as_deref().unwrap_or(&cur.code))
    .bind(edit.name.as_deref().unwrap_or(&cur.name))
    .bind(next_building)
    .bind(edit.capacity.unwrap_or(cur.capacity))
    .bind(next_tech)
    .fetch_one(&mut *tx)
    .await
    .map_err(map_pg_conflict)?;
    tx.commit().await?;
    Ok(Some(updated.into()))
}

pub(crate) async fn find_room_by_id(pool: &PgPool, id: Uuid) -> Result<Option<ExamRoom>, AppError> {
    let row: Option<RoomRow> = sqlx::query_as(
        "SELECT id, event_id, code, name, building, capacity, technician_user_id,
                token_rotation, created_at, updated_at
         FROM exam_rooms WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(Into::into))
}

pub(crate) async fn list_rooms_by_event(
    pool: &PgPool,
    event_id: Uuid,
) -> Result<Vec<ExamRoom>, AppError> {
    let rows: Vec<RoomRow> = sqlx::query_as(
        "SELECT id, event_id, code, name, building, capacity, technician_user_id,
                token_rotation, created_at, updated_at
         FROM exam_rooms WHERE event_id = $1
         ORDER BY code ASC, id ASC",
    )
    .bind(event_id)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

pub(crate) async fn list_rooms_by_event_status(
    pool: &PgPool,
    status: ExamEventStatus,
) -> Result<Vec<ExamRoom>, AppError> {
    let rows: Vec<RoomRow> = sqlx::query_as(
        "SELECT r.id, r.event_id, r.code, r.name, r.building, r.capacity, r.technician_user_id,
                r.token_rotation, r.created_at, r.updated_at
         FROM exam_rooms r
         JOIN exam_events e ON e.id = r.event_id
         WHERE e.status = $1
         ORDER BY r.event_id ASC, r.code ASC, r.id ASC",
    )
    .bind(event_status_str(status))
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

pub(crate) async fn list_rooms_by_technician(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Vec<ExamRoom>, AppError> {
    let rows: Vec<RoomRow> = sqlx::query_as(
        "SELECT id, event_id, code, name, building, capacity, technician_user_id,
                token_rotation, created_at, updated_at
         FROM exam_rooms WHERE technician_user_id = $1
         ORDER BY event_id ASC, code ASC, id ASC",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

pub(crate) async fn list_rooms_supervised_by(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Vec<ExamRoom>, AppError> {
    let rows: Vec<RoomRow> = sqlx::query_as(
        "SELECT DISTINCT r.id, r.event_id, r.code, r.name, r.building, r.capacity,
                r.technician_user_id, r.token_rotation, r.created_at, r.updated_at
         FROM exam_rooms r
         JOIN exam_room_supervisors s ON s.room_id = r.id
         WHERE s.actual_user_id = $1 OR s.scheduled_user_id = $1
         ORDER BY r.event_id ASC, r.code ASC, r.id ASC",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(Into::into).collect())
}

pub(crate) async fn rotate_room_token(
    pool: &PgPool,
    id: Uuid,
    audit: &NewExamSessionAuditLog,
) -> Result<Option<ExamRoom>, AppError> {
    let mut tx = pool.begin().await?;
    let row: Option<RoomRow> = sqlx::query_as(
        "UPDATE exam_rooms
         SET token_rotation = token_rotation + 1, updated_at = now()
         WHERE id = $1
         RETURNING id, event_id, code, name, building, capacity, technician_user_id,
                   token_rotation, created_at, updated_at",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some(updated) = row else {
        return Ok(None);
    };
    insert_audit_tx(&mut tx, audit).await?;
    tx.commit().await?;
    Ok(Some(updated.into()))
}
