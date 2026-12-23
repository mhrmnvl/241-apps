use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::LIVE_SCHEDULE_PREDICATE;
use crate::modules::schedules::domain::schedule_dtos::{ScheduleRefDto, TimetableLessonDto};
use crate::modules::schedules::domain::schedule_inputs::LessonsScope;
use crate::shared::day::Day;
use crate::shared::time_format::format_hh_mm;

#[derive(FromRow)]
struct ScheduleRefRow {
    id: Uuid,
    teaching_assignment_id: Uuid,
    time_slot_id: Uuid,
}

#[derive(FromRow)]
pub(crate) struct TimetableLessonRow {
    pub id: Uuid,
    pub start_time: jiff_sqlx::Time,
    pub end_time: jiff_sqlx::Time,
    pub order: i32,
    pub subject_name: String,
    pub classroom_code: String,
    pub classroom_grade_name: String,
    pub employee_id: Uuid,
    pub room: Option<String>,
}

impl TimetableLessonRow {
    pub(crate) fn into_dto(self, employee_user_id: Option<Uuid>) -> TimetableLessonDto {
        TimetableLessonDto {
            id: self.id,
            start_time: format_hh_mm(self.start_time.to_jiff()),
            end_time: format_hh_mm(self.end_time.to_jiff()),
            order: self.order,
            subject_name: self.subject_name,
            classroom_code: self.classroom_code,
            classroom_grade_name: self.classroom_grade_name,
            employee_user_id,
            room: self.room,
        }
    }
}

pub(crate) async fn find_refs_by_ids(
    pool: &PgPool,
    ids: &[Uuid],
) -> Result<Vec<ScheduleRefDto>, AppError> {
    let rows: Vec<ScheduleRefRow> = sqlx::query_as(
        "SELECT id, teaching_assignment_id, time_slot_id
         FROM schedules
         WHERE id = ANY($1) AND deleted_at IS NULL
         ORDER BY id ASC",
    )
    .bind(ids)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| ScheduleRefDto {
            id: row.id,
            teaching_assignment_id: row.teaching_assignment_id,
            time_slot_id: row.time_slot_id,
        })
        .collect())
}

pub(crate) async fn find_lessons(
    pool: &PgPool,
    day: Day,
    semester_id: Uuid,
    scope: LessonsScope,
) -> Result<Vec<TimetableLessonRow>, AppError> {
    let (classroom_id, employee_id) = match scope {
        LessonsScope::Classroom(cid) => (Some(cid), None),
        LessonsScope::Employee(eid) => (None, Some(eid)),
    };
    let sql = format!(
        "SELECT
             sch.id, ts.start_time, ts.end_time, ts.\"order\" AS \"order\",
             subj.name AS subject_name, c.code AS classroom_code,
             g.name AS classroom_grade_name, ta.employee_id, sch.room
         FROM schedules sch
         JOIN teaching_assignments ta ON ta.id = sch.teaching_assignment_id
         JOIN subjects subj ON subj.id = ta.subject_id
         JOIN classrooms c ON c.id = ta.classroom_id
         JOIN grades g ON g.id = c.grade_id
         JOIN semesters s ON s.id = ta.semester_id
         JOIN academic_years ay ON ay.id = s.academic_year_id
         JOIN time_slots ts ON ts.id = sch.time_slot_id
         WHERE {LIVE_SCHEDULE_PREDICATE}
           AND sch.day = $1
           AND ta.semester_id = $2
           AND ($3::uuid IS NULL OR ta.classroom_id = $3)
           AND ($4::uuid IS NULL OR ta.employee_id = $4)
         ORDER BY ts.\"order\" ASC, ts.start_time ASC, sch.id ASC"
    );
    let rows: Vec<TimetableLessonRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(day.as_str())
        .bind(semester_id)
        .bind(classroom_id)
        .bind(employee_id)
        .fetch_all(pool)
        .await?;
    Ok(rows)
}
