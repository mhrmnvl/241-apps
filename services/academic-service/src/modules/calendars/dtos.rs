use chrono::{NaiveDate, NaiveTime};
use platform_core::patch::PatchField;
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub(crate) struct ValidatedCreateAcademicCalendar {
    pub academic_year_id: Uuid,
    pub semester_id: Option<Uuid>,
    pub title: String,
    pub type_id: Uuid,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub start_time: Option<NaiveTime>,
    pub end_time: Option<NaiveTime>,
    pub description: Option<String>,
    pub classroom_ids: Vec<Uuid>,
}

#[derive(Debug, Clone)]
pub(crate) struct ValidatedUpdateAcademicCalendar {
    pub academic_year_id: Option<Uuid>,
    pub semester_id: PatchField<Uuid>,
    pub title: Option<String>,
    pub type_id: Option<Uuid>,
    pub start_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
    pub start_time: PatchField<NaiveTime>,
    pub end_time: PatchField<NaiveTime>,
    pub description: PatchField<String>,
    pub classroom_ids: Option<Vec<Uuid>>,
}

#[derive(Debug, Clone)]
pub(crate) struct ResolvedCalendarUpdate {
    pub academic_year_id: Uuid,
    pub semester_id: Option<Uuid>,
    pub title: Option<String>,
    pub type_id: Uuid,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub start_time: Option<NaiveTime>,
    pub end_time: Option<NaiveTime>,
    pub description: PatchField<String>,
    pub classroom_ids: Option<Vec<Uuid>>,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CalendarAcademicYearRefDto {
    pub id: Uuid,
    pub name: String,
    pub is_active: bool,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CalendarSemesterTypeRefDto {
    pub id: Uuid,
    pub name: String,
    pub sequence: i32,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CalendarSemesterRefDto {
    pub id: Uuid,
    pub academic_year_id: Uuid,
    pub type_id: Uuid,
    #[serde(rename = "type")]
    pub semester_type: CalendarSemesterTypeRefDto,
    pub start_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
    pub is_active: bool,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CalendarTypeRefDto {
    pub id: Uuid,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CalendarClassroomRefDto {
    pub id: Uuid,
    pub code: String,
    pub name: Option<String>,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AcademicCalendarDto {
    pub id: Uuid,
    pub academic_year_id: Uuid,
    pub semester_id: Option<Uuid>,
    pub title: String,
    pub type_id: Uuid,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub start_time: Option<String>,
    pub end_time: Option<String>,
    pub description: Option<String>,
    pub academic_year: CalendarAcademicYearRefDto,
    pub semester: Option<CalendarSemesterRefDto>,
    #[serde(rename = "type")]
    pub calendar_type: CalendarTypeRefDto,
    pub classrooms: Vec<CalendarClassroomRefDto>,
}

#[derive(Debug, Clone)]
pub(crate) struct PagedAcademicCalendars {
    pub items: Vec<AcademicCalendarDto>,
    pub total: i64,
}

#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct CalendarListFilter {
    pub academic_year: Option<Uuid>,
    pub semester: Option<Uuid>,
    pub calendar_type: Option<Uuid>,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct CalendarState {
    pub academic_year_id: Uuid,
    pub semester_id: Option<Uuid>,
    pub type_id: Uuid,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub start_time: Option<NaiveTime>,
    pub end_time: Option<NaiveTime>,
}
