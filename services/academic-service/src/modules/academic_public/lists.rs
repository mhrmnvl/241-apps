use jiff::civil::Date;
use serde::Serialize;
use utoipa::ToSchema;

use crate::shared::day::Day;

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AcademicPublicAchievementDto {
    pub name: String,
    pub field_name: Option<String>,
    pub level_name: Option<String>,
    pub rank: Option<String>,
    pub achieved_on: Option<Date>,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AcademicPublicCalendarEntryDto {
    pub title: String,
    pub type_name: String,
    pub start_date: Date,
    pub end_date: Date,
    #[schema(example = "08:00")]
    pub start_time: Option<String>,
    #[schema(example = "11:00")]
    pub end_time: Option<String>,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AcademicPublicSlotDto {
    pub order: i32,
    #[schema(example = "07:00")]
    pub start_time: String,
    #[schema(example = "07:40")]
    pub end_time: String,
    pub name: String,
    pub is_lesson: bool,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AcademicPublicDayDto {
    pub day: Day,
    pub slots: Vec<AcademicPublicSlotDto>,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AcademicPublicTimetableDto {
    pub classroom_name: String,
    pub days: Vec<AcademicPublicDayDto>,
}
