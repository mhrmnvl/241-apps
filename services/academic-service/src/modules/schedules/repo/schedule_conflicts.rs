use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use super::{
    CONFLICT_SELECT, LIVE_SCHEDULE_PREDICATE, ScheduleConflictRow, TeachingAssignmentBrief,
};
use crate::modules::schedules::domain::schedule_dtos::ScheduleConflictInfo;
use crate::shared::day::Day;

pub(crate) async fn find_live_teaching_assignment(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<TeachingAssignmentBrief>, AppError> {
    let row: Option<TeachingAssignmentBrief> = sqlx::query_as(
        "SELECT ta.employee_id, ta.classroom_id, ta.semester_id
         FROM teaching_assignments ta
         JOIN subjects subj ON subj.id = ta.subject_id
         JOIN classrooms c ON c.id = ta.classroom_id
         JOIN grades g ON g.id = c.grade_id
         JOIN semesters s ON s.id = ta.semester_id
         JOIN academic_years ay ON ay.id = s.academic_year_id
         WHERE ta.id = $1 AND ta.deleted_at IS NULL AND subj.deleted_at IS NULL
           AND c.deleted_at IS NULL AND g.deleted_at IS NULL
           AND s.deleted_at IS NULL AND ay.deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    Ok(row)
}

pub(crate) async fn live_time_slot_exists(pool: &PgPool, id: Uuid) -> Result<bool, AppError> {
    let found: bool = sqlx::query_scalar(
        "SELECT EXISTS(
            SELECT 1 FROM time_slots ts
            JOIN time_slot_types tst ON tst.id = ts.type_id
            WHERE ts.id = $1 AND ts.deleted_at IS NULL AND tst.deleted_at IS NULL
        )",
    )
    .bind(id)
    .fetch_one(pool)
    .await?;
    Ok(found)
}

pub(crate) async fn has_duplicate(
    pool: &PgPool,
    teaching_assignment_id: Uuid,
    day: Day,
    time_slot_id: Uuid,
    exclude_id: Option<Uuid>,
) -> Result<bool, AppError> {
    let found: bool = sqlx::query_scalar(
        "SELECT EXISTS(
            SELECT 1 FROM schedules
            WHERE teaching_assignment_id = $1 AND day = $2 AND time_slot_id = $3
              AND deleted_at IS NULL AND ($4::uuid IS NULL OR id <> $4)
        )",
    )
    .bind(teaching_assignment_id)
    .bind(day.as_str())
    .bind(time_slot_id)
    .bind(exclude_id)
    .fetch_one(pool)
    .await?;
    Ok(found)
}

async fn find_conflict_by_column(
    pool: &PgPool,
    column: &'static str,
    entity_id: Uuid,
    semester_id: Uuid,
    time_slot_id: Uuid,
    day: Day,
    exclude_id: Option<Uuid>,
) -> Result<Option<ScheduleConflictInfo>, AppError> {
    let sql = format!(
        "{CONFLICT_SELECT}
         WHERE {LIVE_SCHEDULE_PREDICATE}
           AND ta.{column} = $1 AND ta.semester_id = $2
           AND sch.time_slot_id = $3 AND sch.day = $4
           AND ($5::uuid IS NULL OR sch.id <> $5)
         LIMIT 1"
    );
    let row: Option<ScheduleConflictRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(entity_id)
        .bind(semester_id)
        .bind(time_slot_id)
        .bind(day.as_str())
        .bind(exclude_id)
        .fetch_optional(pool)
        .await?;
    row.map(ScheduleConflictRow::into_info).transpose()
}

pub(crate) async fn find_classroom_conflict(
    pool: &PgPool,
    classroom_id: Uuid,
    semester_id: Uuid,
    time_slot_id: Uuid,
    day: Day,
    exclude_id: Option<Uuid>,
) -> Result<Option<ScheduleConflictInfo>, AppError> {
    find_conflict_by_column(
        pool,
        "classroom_id",
        classroom_id,
        semester_id,
        time_slot_id,
        day,
        exclude_id,
    )
    .await
}

pub(crate) async fn find_teacher_conflict(
    pool: &PgPool,
    employee_id: Uuid,
    semester_id: Uuid,
    time_slot_id: Uuid,
    day: Day,
    exclude_id: Option<Uuid>,
) -> Result<Option<ScheduleConflictInfo>, AppError> {
    find_conflict_by_column(
        pool,
        "employee_id",
        employee_id,
        semester_id,
        time_slot_id,
        day,
        exclude_id,
    )
    .await
}
