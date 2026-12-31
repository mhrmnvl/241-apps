pub(super) mod bulk;
pub(super) mod commands;
pub(super) mod queries;

use std::collections::HashMap;

use service_kit::error::AppError;
use sqlx::{Executor, FromRow, Postgres};
use uuid::Uuid;

use super::dto::{
    AcademicCalendarDto, CalendarAcademicYearRefDto, CalendarClassroomRefDto,
    CalendarSemesterRefDto, CalendarSemesterTypeRefDto, CalendarTypeRefDto,
};
use crate::modules::reference_data::SemesterTypeCode;
use crate::shared::time_format::format_hh_mm;

pub(super) const CALENDAR_DETAIL_SELECT: &str = "SELECT ac.id,
            ac.academic_year_id,
            ay.name AS academic_year_name,
            ay.is_active AS academic_year_is_active,
            ac.semester_id,
            s.id AS sem_id,
            s.academic_year_id AS sem_academic_year_id,
            s.type_id AS sem_type_id,
            st.code AS sem_type_code,
            st.name AS sem_type_name,
            st.sequence AS sem_type_sequence,
            s.start_date AS sem_start_date,
            s.end_date AS sem_end_date,
            s.is_active AS sem_is_active,
            ac.title,
            ac.type_id,
            act.name AS type_name,
            ac.start_date,
            ac.end_date,
            ac.start_time,
            ac.end_time,
            ac.description,
            ac.is_public
     FROM academic_calendars ac
     JOIN academic_years ay ON ay.id = ac.academic_year_id
     JOIN academic_calendar_types act ON act.id = ac.type_id
     LEFT JOIN semesters s ON s.id = ac.semester_id AND s.deleted_at IS NULL
     LEFT JOIN semester_types st ON st.id = s.type_id";

#[derive(FromRow)]
pub(super) struct CalendarDetailRow {
    pub id: Uuid,
    pub academic_year_id: Uuid,
    pub academic_year_name: String,
    pub academic_year_is_active: bool,
    pub semester_id: Option<Uuid>,
    pub sem_id: Option<Uuid>,
    pub sem_academic_year_id: Option<Uuid>,
    pub sem_type_id: Option<Uuid>,
    pub sem_type_code: Option<SemesterTypeCode>,
    pub sem_type_name: Option<String>,
    pub sem_type_sequence: Option<i32>,
    pub sem_start_date: Option<jiff_sqlx::Date>,
    pub sem_end_date: Option<jiff_sqlx::Date>,
    pub sem_is_active: Option<bool>,
    pub title: String,
    pub type_id: Uuid,
    pub type_name: String,
    pub start_date: jiff_sqlx::Date,
    pub end_date: jiff_sqlx::Date,
    pub start_time: Option<jiff_sqlx::Time>,
    pub end_time: Option<jiff_sqlx::Time>,
    pub description: Option<String>,
    pub is_public: bool,
}

fn build_semester_ref(row: &CalendarDetailRow) -> Option<CalendarSemesterRefDto> {
    Some(CalendarSemesterRefDto {
        id: row.sem_id?,
        academic_year_id: row.sem_academic_year_id?,
        type_id: row.sem_type_id?,
        semester_type: CalendarSemesterTypeRefDto {
            id: row.sem_type_id?,
            code: row.sem_type_code?,
            name: row.sem_type_name.clone()?,
            sequence: row.sem_type_sequence?,
        },
        start_date: row.sem_start_date.map(jiff_sqlx::Date::to_jiff),
        end_date: row.sem_end_date.map(jiff_sqlx::Date::to_jiff),
        is_active: row.sem_is_active?,
    })
}

impl From<CalendarDetailRow> for AcademicCalendarDto {
    fn from(row: CalendarDetailRow) -> Self {
        let semester = build_semester_ref(&row);
        Self {
            id: row.id,
            academic_year_id: row.academic_year_id,
            semester_id: row.semester_id,
            title: row.title,
            type_id: row.type_id,
            start_date: row.start_date.to_jiff(),
            end_date: row.end_date.to_jiff(),
            start_time: row.start_time.map(|time| format_hh_mm(time.to_jiff())),
            end_time: row.end_time.map(|time| format_hh_mm(time.to_jiff())),
            description: row.description,
            academic_year: CalendarAcademicYearRefDto {
                id: row.academic_year_id,
                name: row.academic_year_name,
                is_active: row.academic_year_is_active,
            },
            semester,
            calendar_type: CalendarTypeRefDto {
                id: row.type_id,
                name: row.type_name,
            },
            classrooms: Vec::new(),
            is_public: row.is_public,
        }
    }
}

#[derive(FromRow)]
struct CalendarClassroomRow {
    academic_calendar_id: Uuid,
    id: Uuid,
    code: String,
    name: Option<String>,
}

pub(super) async fn hydrate_classrooms<'e, E>(
    exec: E,
    items: &mut [AcademicCalendarDto],
) -> Result<(), AppError>
where
    E: Executor<'e, Database = Postgres>,
{
    if items.is_empty() {
        return Ok(());
    }
    let ids: Vec<Uuid> = items.iter().map(|item| item.id).collect();
    let rows: Vec<CalendarClassroomRow> = sqlx::query_as(
        "SELECT acc.academic_calendar_id, c.id, c.code, c.name
         FROM academic_calendar_classrooms acc
         JOIN classrooms c ON c.id = acc.classroom_id
         JOIN grades g ON g.id = c.grade_id
         WHERE acc.academic_calendar_id = ANY($1)
           AND c.deleted_at IS NULL
         ORDER BY acc.academic_calendar_id ASC, g.level ASC, length(c.code) ASC, c.code ASC, c.id ASC",
    )
    .bind(&ids)
    .fetch_all(exec)
    .await?;

    let mut by_calendar: HashMap<Uuid, Vec<CalendarClassroomRefDto>> = HashMap::new();
    for row in rows {
        by_calendar
            .entry(row.academic_calendar_id)
            .or_default()
            .push(CalendarClassroomRefDto {
                id: row.id,
                code: row.code,
                name: row.name,
            });
    }
    for item in items {
        if let Some(classrooms) = by_calendar.remove(&item.id) {
            item.classrooms = classrooms;
        }
    }
    Ok(())
}
