use service_kit::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::super::timetable::{Period, RawBreak, RawLesson};
use crate::shared::day::Day;

const MAX_LESSONS: i64 = 3_000;

#[derive(FromRow)]
struct LessonRow {
    classroom_id: Uuid,
    classroom_code: String,
    classroom_name: Option<String>,
    grade_name: String,
    grade_level: i32,
    day: String,
    start_time: jiff_sqlx::Time,
    end_time: jiff_sqlx::Time,
    subject_name: String,
}

impl LessonRow {
    fn into_lesson(self) -> Result<RawLesson, AppError> {
        Ok(RawLesson {
            classroom_id: self.classroom_id,
            classroom_code: self.classroom_code,
            classroom_name: self.classroom_name,
            grade_name: self.grade_name,
            grade_level: self.grade_level,
            day: Day::from_db(&self.day)?,
            period: Period {
                start: self.start_time.to_jiff(),
                end: self.end_time.to_jiff(),
                name: self.subject_name,
            },
        })
    }
}

pub(crate) async fn fetch_lessons(pool: &PgPool) -> Result<Vec<RawLesson>, AppError> {
    let rows: Vec<LessonRow> = sqlx::query_as(
        "SELECT DISTINCT g.level AS grade_level, c.code AS classroom_code, c.id AS classroom_id,
                c.name AS classroom_name, g.name AS grade_name, sch.day,
                ts.start_time, ts.end_time, subj.name AS subject_name
         FROM semesters s
         JOIN academic_years ay ON ay.id = s.academic_year_id
              AND ay.is_active AND ay.deleted_at IS NULL
         JOIN teaching_assignments ta ON ta.semester_id = s.id AND ta.deleted_at IS NULL
         JOIN schedules sch ON sch.teaching_assignment_id = ta.id AND sch.deleted_at IS NULL
         JOIN time_slots ts ON ts.id = sch.time_slot_id AND ts.deleted_at IS NULL
         JOIN time_slot_types tst ON tst.id = ts.type_id AND tst.is_lesson
         JOIN subjects subj ON subj.id = ta.subject_id AND subj.deleted_at IS NULL
         JOIN classrooms c ON c.id = ta.classroom_id AND c.is_active AND c.deleted_at IS NULL
         JOIN grades g ON g.id = c.grade_id AND g.is_active AND g.deleted_at IS NULL
         WHERE s.is_active AND s.deleted_at IS NULL
         ORDER BY g.level ASC, c.code ASC, c.id ASC, sch.day ASC, ts.start_time ASC
         LIMIT $1",
    )
    .bind(MAX_LESSONS)
    .fetch_all(pool)
    .await?;
    rows.into_iter().map(LessonRow::into_lesson).collect()
}

pub(crate) async fn fetch_breaks(pool: &PgPool) -> Result<Vec<RawBreak>, AppError> {
    let rows: Vec<(String, jiff_sqlx::Time, jiff_sqlx::Time, Vec<String>)> = sqlx::query_as(
        "SELECT ts.name, ts.start_time, ts.end_time, tst.days::text[]
         FROM time_slots ts
         JOIN time_slot_types tst ON tst.id = ts.type_id
         WHERE ts.deleted_at IS NULL AND NOT tst.is_lesson
         ORDER BY ts.start_time ASC, ts.id ASC",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(name, start, end, days)| RawBreak {
            days,
            period: Period {
                start: start.to_jiff(),
                end: end.to_jiff(),
                name,
            },
        })
        .collect())
}
