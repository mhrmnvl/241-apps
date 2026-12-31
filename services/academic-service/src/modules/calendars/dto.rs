use jiff::civil::{Date, Time};
use serde::Serialize;
use service_kit::patch::PatchField;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::reference_data::SemesterTypeCode;

#[derive(Debug, Clone)]
pub(crate) struct ValidatedCreateAcademicCalendar {
    pub academic_year_id: Uuid,
    pub semester_id: Option<Uuid>,
    pub title: String,
    pub type_id: Uuid,
    pub start_date: Date,
    pub end_date: Date,
    pub start_time: Option<Time>,
    pub end_time: Option<Time>,
    pub description: Option<String>,
    pub classroom_ids: Vec<Uuid>,
    pub is_public: bool,
}

#[derive(Debug, Clone)]
pub(crate) struct ValidatedUpdateAcademicCalendar {
    pub academic_year_id: Option<Uuid>,
    pub semester_id: PatchField<Uuid>,
    pub title: Option<String>,
    pub type_id: Option<Uuid>,
    pub start_date: Option<Date>,
    pub end_date: Option<Date>,
    pub start_time: PatchField<Time>,
    pub end_time: PatchField<Time>,
    pub description: PatchField<String>,
    pub classroom_ids: Option<Vec<Uuid>>,
    pub is_public: Option<bool>,
}

#[derive(Debug, Clone)]
pub(crate) struct ResolvedCalendarUpdate {
    pub academic_year_id: Uuid,
    pub semester_id: Option<Uuid>,
    pub title: Option<String>,
    pub type_id: Uuid,
    pub start_date: Date,
    pub end_date: Date,
    pub start_time: Option<Time>,
    pub end_time: Option<Time>,
    pub description: PatchField<String>,
    pub classroom_ids: Option<Vec<Uuid>>,
    pub is_public: Option<bool>,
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
    pub code: SemesterTypeCode,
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
    pub start_date: Option<Date>,
    pub end_date: Option<Date>,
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
    pub start_date: Date,
    pub end_date: Date,
    pub start_time: Option<String>,
    pub end_time: Option<String>,
    pub description: Option<String>,
    pub academic_year: CalendarAcademicYearRefDto,
    pub semester: Option<CalendarSemesterRefDto>,
    #[serde(rename = "type")]
    pub calendar_type: CalendarTypeRefDto,
    pub classrooms: Vec<CalendarClassroomRefDto>,
    pub is_public: bool,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SchoolHolidayDto {
    pub id: Uuid,
    pub title: String,
    pub start_date: Date,
    pub end_date: Date,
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
    pub is_public: Option<bool>,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct CalendarState {
    pub academic_year_id: Uuid,
    pub semester_id: Option<Uuid>,
    pub type_id: Uuid,
    pub start_date: Date,
    pub end_date: Date,
    pub start_time: Option<Time>,
    pub end_time: Option<Time>,
}
