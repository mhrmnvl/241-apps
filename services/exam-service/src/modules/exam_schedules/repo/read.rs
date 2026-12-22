use jiff::Timestamp;
use platform_core::ids::dedup_uuids;
use sqlx::PgPool;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_schedules::domain::ExamSchedule;

use super::{SCHEDULE_SELECT, ScheduleRow};

pub(crate) async fn find_by_id(pool: &PgPool, id: Uuid) -> Result<Option<ExamSchedule>, ExamError> {
    let sql = format!("{SCHEDULE_SELECT} WHERE s.id = $1");
    let row: Option<ScheduleRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await?;
    row.map(ScheduleRow::into_entity).transpose()
}

pub(crate) async fn find_by_ids(
    pool: &PgPool,
    ids: &[Uuid],
) -> Result<Vec<ExamSchedule>, ExamError> {
    let unique = dedup_uuids(ids.iter().copied());
    if unique.is_empty() {
        return Ok(Vec::new());
    }
    let sql = format!("{SCHEDULE_SELECT} WHERE s.id = ANY($1) ORDER BY s.starts_at ASC, s.id ASC");
    let rows: Vec<ScheduleRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(&unique)
        .fetch_all(pool)
        .await?;
    rows.into_iter().map(ScheduleRow::into_entity).collect()
}

pub(crate) async fn find_for_classroom(
    pool: &PgPool,
    classroom_id: Uuid,
    semester_id: Uuid,
) -> Result<Vec<ExamSchedule>, ExamError> {
    let sql = format!(
        "{SCHEDULE_SELECT}
         WHERE s.classroom_id = $1
           AND s.semester_id = $2
           AND s.status = 'SCHEDULED'
           AND s.kind = 'REGULAR'
         ORDER BY s.starts_at ASC, s.id ASC"
    );
    let rows: Vec<ScheduleRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(classroom_id)
        .bind(semester_id)
        .fetch_all(pool)
        .await?;
    rows.into_iter().map(ScheduleRow::into_entity).collect()
}

pub(crate) async fn find_makeups_of(
    pool: &PgPool,
    original_id: Uuid,
) -> Result<Vec<ExamSchedule>, ExamError> {
    let sql = format!(
        "{SCHEDULE_SELECT}
         WHERE s.kind = 'MAKEUP' AND s.makeup_of_id = $1
         ORDER BY s.starts_at ASC, s.id ASC"
    );
    let rows: Vec<ScheduleRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(original_id)
        .fetch_all(pool)
        .await?;
    rows.into_iter().map(ScheduleRow::into_entity).collect()
}

pub(crate) async fn find_makeups_for_student(
    pool: &PgPool,
    student_id: Uuid,
    semester_id: Uuid,
) -> Result<Vec<ExamSchedule>, ExamError> {
    let sql = format!(
        "{SCHEDULE_SELECT}
         WHERE s.kind = 'MAKEUP'
           AND s.status = 'SCHEDULED'
           AND s.semester_id = $2
           AND EXISTS (
               SELECT 1 FROM exam_schedule_participants sp
               WHERE sp.schedule_id = s.id AND sp.student_id = $1
           )
         ORDER BY s.starts_at ASC, s.id ASC"
    );
    let rows: Vec<ScheduleRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(student_id)
        .bind(semester_id)
        .fetch_all(pool)
        .await?;
    rows.into_iter().map(ScheduleRow::into_entity).collect()
}

pub(crate) async fn list_offline_by_semester(
    pool: &PgPool,
    semester_id: Uuid,
) -> Result<Vec<ExamSchedule>, ExamError> {
    let sql = format!(
        "{SCHEDULE_SELECT}
         WHERE s.semester_id = $1
           AND s.delivery_mode = 'OFFLINE'
           AND s.kind = 'REGULAR'
           AND s.status <> 'CANCELLED'
         ORDER BY s.starts_at ASC, s.id ASC"
    );
    let rows: Vec<ScheduleRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(semester_id)
        .fetch_all(pool)
        .await?;
    rows.into_iter().map(ScheduleRow::into_entity).collect()
}

pub(crate) async fn list_schedules_for_event_window(
    pool: &PgPool,
    event_id: Uuid,
    from: Timestamp,
    to: Timestamp,
) -> Result<Vec<ExamSchedule>, ExamError> {
    let sql = format!(
        "{SCHEDULE_SELECT}
         WHERE s.event_id = $1
           AND s.kind = 'REGULAR'
           AND s.starts_at < $3
           AND s.ends_at > $2
         ORDER BY s.starts_at ASC, s.id ASC"
    );
    let rows: Vec<ScheduleRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(event_id)
        .bind(jiff_sqlx::Timestamp::from(from))
        .bind(jiff_sqlx::Timestamp::from(to))
        .fetch_all(pool)
        .await?;
    rows.into_iter().map(ScheduleRow::into_entity).collect()
}

pub(crate) async fn list_ids_by_package(
    pool: &PgPool,
    package_id: Uuid,
) -> Result<Vec<Uuid>, ExamError> {
    let ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM exam_schedules WHERE package_id = $1 ORDER BY starts_at ASC, id ASC",
    )
    .bind(package_id)
    .fetch_all(pool)
    .await?;
    Ok(ids)
}
