use service_kit::error::AppError;
use sqlx::{FromRow, PgPool};

use super::super::lists::{AcademicPublicAchievementDto, AcademicPublicCalendarEntryDto};
use crate::shared::time_format::format_hh_mm;

const MAX_ACHIEVEMENTS: i64 = 60;
const MAX_CALENDAR_ENTRIES: i64 = 300;

#[derive(FromRow)]
struct AchievementRow {
    name: String,
    field_name: Option<String>,
    level_name: Option<String>,
    rank: Option<String>,
    achieved_on: Option<jiff_sqlx::Date>,
}

#[derive(FromRow)]
struct CalendarRow {
    title: String,
    type_name: String,
    start_date: jiff_sqlx::Date,
    end_date: jiff_sqlx::Date,
    start_time: Option<jiff_sqlx::Time>,
    end_time: Option<jiff_sqlx::Time>,
}

pub(crate) async fn fetch_achievements(
    pool: &PgPool,
) -> Result<Vec<AcademicPublicAchievementDto>, AppError> {
    let rows: Vec<AchievementRow> = sqlx::query_as(
        "SELECT MIN(BTRIM(a.name) COLLATE \"C\") AS name, f.name AS field_name,
                l.name AS level_name, MIN(BTRIM(a.rank) COLLATE \"C\") AS rank, a.achieved_on
         FROM student_achievements a
         LEFT JOIN competition_fields f ON f.id = a.field_id
         LEFT JOIN competition_levels l ON l.id = a.level_id
         WHERE a.is_public AND a.deleted_at IS NULL
         GROUP BY LOWER(BTRIM(a.name)), f.name, l.name, LOWER(BTRIM(a.rank)), a.achieved_on
         ORDER BY a.achieved_on DESC NULLS LAST, name ASC, rank ASC, field_name ASC, level_name ASC
         LIMIT $1",
    )
    .bind(MAX_ACHIEVEMENTS)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| AcademicPublicAchievementDto {
            name: row.name,
            field_name: row.field_name,
            level_name: row.level_name,
            rank: row.rank,
            achieved_on: row.achieved_on.map(jiff_sqlx::Date::to_jiff),
        })
        .collect())
}

pub(crate) async fn fetch_calendar(
    pool: &PgPool,
) -> Result<Vec<AcademicPublicCalendarEntryDto>, AppError> {
    let rows: Vec<CalendarRow> = sqlx::query_as(
        "SELECT ac.title, act.name AS type_name, ac.start_date, ac.end_date,
                ac.start_time, ac.end_time
         FROM academic_calendars ac
         JOIN academic_years ay ON ay.id = ac.academic_year_id
              AND ay.is_active AND ay.deleted_at IS NULL
         JOIN academic_calendar_types act ON act.id = ac.type_id
         WHERE ac.is_public AND ac.deleted_at IS NULL
           AND ac.end_date >= LEAST(
             make_date(ay.start_year, 7, 1),
             (SELECT MIN(s.start_date) FROM semesters s
              WHERE s.academic_year_id = ay.id AND s.deleted_at IS NULL)
           )
         ORDER BY ac.start_date ASC, ac.start_time ASC NULLS FIRST, ac.title ASC, ac.id ASC
         LIMIT $1",
    )
    .bind(MAX_CALENDAR_ENTRIES)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| AcademicPublicCalendarEntryDto {
            title: row.title,
            type_name: row.type_name,
            start_date: row.start_date.to_jiff(),
            end_date: row.end_date.to_jiff(),
            start_time: row.start_time.map(|time| format_hh_mm(time.to_jiff())),
            end_time: row.end_time.map(|time| format_hh_mm(time.to_jiff())),
        })
        .collect())
}
