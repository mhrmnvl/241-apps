use std::str::FromStr;

use jiff::Timestamp;
use jiff_sqlx::Timestamp as SqlxTs;
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_activities::assert_event_type_change_allowed;
use crate::modules::exam_rooms::domain::{
    ExamEvent, ExamEventEdit, ExamEventStatus, NewExamEvent, event_status_str,
};
use crate::shared::policy::ExamType;

#[derive(sqlx::FromRow)]
struct EventRow {
    id: Uuid,
    semester_id: Uuid,
    name: String,
    #[sqlx(rename = "type")]
    exam_type: String,
    starts_at: SqlxTs,
    ends_at: SqlxTs,
    late_tolerance_minutes: i32,
    min_submit_minutes: i32,
    status: String,
    created_by_id: Uuid,
    created_at: SqlxTs,
    updated_at: SqlxTs,
}

impl TryFrom<EventRow> for ExamEvent {
    type Error = ExamError;

    fn try_from(row: EventRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            semester_id: row.semester_id,
            name: row.name,
            exam_type: ExamType::from_str(&row.exam_type)?,
            starts_at: row.starts_at.to_jiff(),
            ends_at: row.ends_at.to_jiff(),
            late_tolerance_minutes: row.late_tolerance_minutes,
            min_submit_minutes: row.min_submit_minutes,
            status: ExamEventStatus::from_str(&row.status)?,
            created_by_id: row.created_by_id,
            created_at: row.created_at.to_jiff(),
            updated_at: row.updated_at.to_jiff(),
        })
    }
}

pub(crate) async fn create_event(
    pool: &PgPool,
    input: &NewExamEvent,
) -> Result<ExamEvent, ExamError> {
    let row: EventRow = sqlx::query_as(
        "INSERT INTO exam_events
         (semester_id, name, type, starts_at, ends_at, late_tolerance_minutes, min_submit_minutes, created_by_id)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8) RETURNING *",
    )
    .bind(input.semester_id)
    .bind(&input.name)
    .bind(input.exam_type.as_str())
    .bind(SqlxTs::from(input.starts_at))
    .bind(SqlxTs::from(input.ends_at))
    .bind(input.late_tolerance_minutes)
    .bind(input.min_submit_minutes)
    .bind(input.created_by_id)
    .fetch_one(pool)
    .await?;
    row.try_into()
}

pub(crate) async fn find_event_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<ExamEvent>, ExamError> {
    let row: Option<EventRow> = sqlx::query_as("SELECT * FROM exam_events WHERE id = $1")
        .bind(id)
        .fetch_optional(pool)
        .await?;
    row.map(TryInto::try_into).transpose()
}

async fn is_event_linked_tx(conn: &mut PgConnection, id: Uuid) -> Result<bool, ExamError> {
    let linked: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM exam_activities WHERE event_id = $1)
             OR EXISTS(SELECT 1 FROM exam_schedules WHERE event_id = $1)",
    )
    .bind(id)
    .fetch_one(conn)
    .await?;
    Ok(linked)
}

pub(crate) async fn update_event_checked(
    pool: &PgPool,
    id: Uuid,
    edit: &ExamEventEdit,
) -> Result<ExamEvent, ExamError> {
    let mut tx = pool.begin().await?;
    let current_row: Option<EventRow> =
        sqlx::query_as("SELECT * FROM exam_events WHERE id = $1 FOR UPDATE")
            .bind(id)
            .fetch_optional(&mut *tx)
            .await?;
    let Some(row) = current_row else {
        return Err(ExamError::not_found("Kegiatan ujian tidak ditemukan"));
    };
    let current = ExamEvent::try_from(row)?;
    if let Some(next_type) = edit.exam_type {
        let linked = is_event_linked_tx(&mut tx, id).await?;
        assert_event_type_change_allowed(current.exam_type, next_type, linked)?;
    }
    let starts = SqlxTs::from(edit.starts_at.unwrap_or(current.starts_at));
    let ends = SqlxTs::from(edit.ends_at.unwrap_or(current.ends_at));
    let late = edit
        .late_tolerance_minutes
        .unwrap_or(current.late_tolerance_minutes);
    let min_sub = edit
        .min_submit_minutes
        .unwrap_or(current.min_submit_minutes);
    let updated: EventRow = sqlx::query_as(
        "UPDATE exam_events
         SET name = $2, type = $3, starts_at = $4, ends_at = $5,
             late_tolerance_minutes = $6, min_submit_minutes = $7, status = $8, updated_at = NOW()
         WHERE id = $1 RETURNING *",
    )
    .bind(id)
    .bind(edit.name.as_deref().unwrap_or(&current.name))
    .bind(edit.exam_type.unwrap_or(current.exam_type).as_str())
    .bind(starts)
    .bind(ends)
    .bind(late)
    .bind(min_sub)
    .bind(event_status_str(edit.status.unwrap_or(current.status)))
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    updated.try_into()
}

pub(crate) async fn list_events(
    pool: &PgPool,
    semester_id: Option<Uuid>,
    status: Option<ExamEventStatus>,
    allowed_ids: Option<&[Uuid]>,
    page: i64,
    limit: i64,
) -> Result<(Vec<ExamEvent>, i64), ExamError> {
    let status_str = status.map(event_status_str);
    let offset = (page - 1).saturating_mul(limit);
    let total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM exam_events
         WHERE ($1::uuid IS NULL OR semester_id = $1)
           AND ($2::text IS NULL OR status = $2)
           AND ($3::uuid[] IS NULL OR id = ANY($3))",
    )
    .bind(semester_id)
    .bind(status_str)
    .bind(allowed_ids)
    .fetch_one(pool)
    .await?;
    let rows: Vec<EventRow> = sqlx::query_as(
        "SELECT * FROM exam_events
         WHERE ($1::uuid IS NULL OR semester_id = $1)
           AND ($2::text IS NULL OR status = $2)
           AND ($3::uuid[] IS NULL OR id = ANY($3))
         ORDER BY starts_at ASC, id ASC LIMIT $4 OFFSET $5",
    )
    .bind(semester_id)
    .bind(status_str)
    .bind(allowed_ids)
    .bind(limit)
    .bind(offset)
    .fetch_all(pool)
    .await?;
    let data = rows
        .into_iter()
        .map(TryInto::try_into)
        .collect::<Result<_, _>>()?;
    Ok((data, total))
}

pub(crate) async fn list_event_ids_supervised_by(
    pool: &PgPool,
    user_id: Uuid,
    at: Timestamp,
) -> Result<Vec<Uuid>, ExamError> {
    let sql = "SELECT DISTINCT r.event_id FROM exam_room_supervisors s \
               JOIN exam_rooms r ON r.id = s.room_id \
               WHERE s.actual_user_id = $1 AND s.ends_at > $2";
    Ok(sqlx::query_scalar(sql)
        .bind(user_id)
        .bind(SqlxTs::from(at))
        .fetch_all(pool)
        .await?)
}

pub(crate) async fn list_event_ids_by_technician(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Vec<Uuid>, ExamError> {
    let sql = "SELECT DISTINCT event_id FROM exam_rooms WHERE technician_user_id = $1";
    Ok(sqlx::query_scalar(sql)
        .bind(user_id)
        .fetch_all(pool)
        .await?)
}
