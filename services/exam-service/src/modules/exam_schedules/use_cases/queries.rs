use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_schedules::domain::{ExamSchedule, ScheduleParticipant};
use crate::modules::exam_schedules::repo;

pub use crate::modules::exam_schedules::repo::list::ExamScheduleGradingQuery;

#[derive(Debug, Clone)]
pub struct PaginatedSchedules {
    pub data: Vec<ExamSchedule>,
    pub total: i64,
    pub page: i64,
    pub limit: i64,
}

pub async fn find_schedule_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<ExamSchedule>, ExamError> {
    repo::read::find_by_id(pool, id).await
}

pub async fn find_schedules_by_ids(
    pool: &PgPool,
    ids: &[Uuid],
) -> Result<Vec<ExamSchedule>, ExamError> {
    repo::read::find_by_ids(pool, ids).await
}

pub async fn find_schedules_for_classroom(
    pool: &PgPool,
    classroom_id: Uuid,
    semester_id: Uuid,
) -> Result<Vec<ExamSchedule>, ExamError> {
    repo::read::find_for_classroom(pool, classroom_id, semester_id).await
}

pub async fn find_makeups_for_student(
    pool: &PgPool,
    student_id: Uuid,
    semester_id: Uuid,
) -> Result<Vec<ExamSchedule>, ExamError> {
    repo::read::find_makeups_for_student(pool, student_id, semester_id).await
}

pub async fn find_makeups_of(
    pool: &PgPool,
    original_id: Uuid,
) -> Result<Vec<ExamSchedule>, ExamError> {
    repo::read::find_makeups_of(pool, original_id).await
}

pub async fn find_participation(
    pool: &PgPool,
    schedule_id: Uuid,
    student_id: Uuid,
) -> Result<Option<ScheduleParticipant>, ExamError> {
    repo::participants::find_participation(pool, schedule_id, student_id).await
}

pub async fn list_schedule_participants(
    pool: &PgPool,
    schedule_id: Uuid,
) -> Result<Vec<ScheduleParticipant>, ExamError> {
    repo::participants::list_participants(pool, schedule_id).await
}

pub async fn list_offline_by_semester(
    pool: &PgPool,
    semester_id: Uuid,
) -> Result<Vec<ExamSchedule>, ExamError> {
    repo::read::list_offline_by_semester(pool, semester_id).await
}

pub async fn list_schedules_for_event_window(
    pool: &PgPool,
    event_id: Uuid,
    from: DateTime<Utc>,
    to: DateTime<Utc>,
) -> Result<Vec<ExamSchedule>, ExamError> {
    repo::read::list_schedules_for_event_window(pool, event_id, from, to).await
}

pub async fn list_schedule_ids_by_package(
    pool: &PgPool,
    package_id: Uuid,
) -> Result<Vec<Uuid>, ExamError> {
    repo::read::list_ids_by_package(pool, package_id).await
}

pub async fn find_schedules_for_grading(
    pool: &PgPool,
    query: &ExamScheduleGradingQuery,
) -> Result<PaginatedSchedules, ExamError> {
    let page = query.page.max(1);
    let limit = query.limit.clamp(1, 1000);
    let (data, total) = repo::list::find_for_grading(pool, query).await?;
    Ok(PaginatedSchedules {
        data,
        total,
        page,
        limit,
    })
}
