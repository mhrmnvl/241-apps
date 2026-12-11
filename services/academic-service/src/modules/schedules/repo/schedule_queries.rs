use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use sqlx::PgPool;
use uuid::Uuid;

use super::{DAY_ORDER_SQL, LIVE_SCHEDULE_PREDICATE, SCHEDULE_SELECT, ScheduleRow};
use crate::modules::schedules::domain::schedule_inputs::ScheduleListFilter;
use crate::shared::day::Day;

const MY_SCHEDULE_LIMIT: i64 = 200;

pub(crate) async fn list_paged(
    pool: &PgPool,
    filter: &ScheduleListFilter,
    resolved_semester_id: Option<Uuid>,
    page: NormalizedPagination,
) -> Result<(Vec<ScheduleRow>, i64), AppError> {
    let day_str = filter.day.map(Day::as_str);
    let count_sql = format!(
        "SELECT COUNT(*)
         FROM schedules sch
         JOIN teaching_assignments ta ON ta.id = sch.teaching_assignment_id
         JOIN subjects subj ON subj.id = ta.subject_id
         JOIN classrooms c ON c.id = ta.classroom_id
         JOIN grades g ON g.id = c.grade_id
         JOIN semesters s ON s.id = ta.semester_id
         JOIN academic_years ay ON ay.id = s.academic_year_id
         JOIN time_slots ts ON ts.id = sch.time_slot_id
         WHERE {LIVE_SCHEDULE_PREDICATE}
           AND ($1::uuid IS NULL OR sch.teaching_assignment_id = $1)
           AND ($2::text IS NULL OR sch.day = $2)
           AND ($3::uuid IS NULL OR sch.time_slot_id = $3)
           AND ($4::uuid IS NULL OR ta.semester_id = $4)"
    );
    let total: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(count_sql))
        .bind(filter.teaching_assignment_id)
        .bind(day_str)
        .bind(filter.time_slot_id)
        .bind(resolved_semester_id)
        .fetch_one(pool)
        .await?;

    let rows_sql = format!(
        "{SCHEDULE_SELECT}
         WHERE {LIVE_SCHEDULE_PREDICATE}
           AND ($1::uuid IS NULL OR sch.teaching_assignment_id = $1)
           AND ($2::text IS NULL OR sch.day = $2)
           AND ($3::uuid IS NULL OR sch.time_slot_id = $3)
           AND ($4::uuid IS NULL OR ta.semester_id = $4)
         ORDER BY {DAY_ORDER_SQL}
         LIMIT $5 OFFSET $6"
    );
    let rows: Vec<ScheduleRow> = sqlx::query_as(sqlx::AssertSqlSafe(rows_sql))
        .bind(filter.teaching_assignment_id)
        .bind(day_str)
        .bind(filter.time_slot_id)
        .bind(resolved_semester_id)
        .bind(page.limit)
        .bind(page.offset)
        .fetch_all(pool)
        .await?;

    Ok((rows, total))
}

pub(crate) async fn find_by_id(pool: &PgPool, id: Uuid) -> Result<Option<ScheduleRow>, AppError> {
    let sql = format!("{SCHEDULE_SELECT} WHERE sch.id = $1 AND {LIVE_SCHEDULE_PREDICATE}");
    let row: Option<ScheduleRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await?;
    Ok(row)
}

pub(crate) async fn find_by_classroom_and_semester(
    pool: &PgPool,
    classroom_id: Uuid,
    semester_id: Uuid,
) -> Result<Vec<ScheduleRow>, AppError> {
    let sql = format!(
        "{SCHEDULE_SELECT}
         WHERE {LIVE_SCHEDULE_PREDICATE}
           AND ta.classroom_id = $1
           AND ta.semester_id = $2
         ORDER BY {DAY_ORDER_SQL}"
    );
    let rows: Vec<ScheduleRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(classroom_id)
        .bind(semester_id)
        .fetch_all(pool)
        .await?;
    Ok(rows)
}

pub(crate) async fn find_by_employee_and_semester(
    pool: &PgPool,
    employee_id: Uuid,
    semester_id: Uuid,
) -> Result<Vec<ScheduleRow>, AppError> {
    let sql = format!(
        "{SCHEDULE_SELECT}
         WHERE {LIVE_SCHEDULE_PREDICATE}
           AND ta.employee_id = $1
           AND ta.semester_id = $2
         ORDER BY {DAY_ORDER_SQL}
         LIMIT $3"
    );
    let rows: Vec<ScheduleRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(employee_id)
        .bind(semester_id)
        .bind(MY_SCHEDULE_LIMIT)
        .fetch_all(pool)
        .await?;
    Ok(rows)
}
