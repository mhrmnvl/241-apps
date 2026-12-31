use std::collections::HashSet;

use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use super::lists::{
    AcademicPublicAchievementDto, AcademicPublicCalendarEntryDto, AcademicPublicTimetableDto,
};
use crate::shared::subject_order::SubjectPlaceRow;

#[derive(Debug, Clone)]
pub(crate) struct RawActiveAcademicYear {
    pub name: String,
}

#[derive(Debug, Clone)]
pub(crate) struct RawActiveCurriculum {
    pub name: String,
}

#[derive(Debug, Clone)]
pub(crate) struct RawGradeCurriculum {
    pub name: String,
    pub is_active: bool,
    pub is_deleted: bool,
    pub subject_ids: HashSet<Uuid>,
}

#[derive(Debug, Clone)]
pub(crate) struct RawGradeRef {
    pub id: Uuid,
    pub name: String,
    pub level: i32,
}

#[derive(Debug, Clone)]
pub(crate) struct RawGradeAcademicYear {
    pub grade: RawGradeRef,
    pub curriculum: Option<RawGradeCurriculum>,
}

#[derive(Debug, Clone)]
pub(crate) struct RawActiveClassroom {
    pub code: String,
    pub name: Option<String>,
    pub grade_level: i32,
    pub grade_name: String,
}

#[derive(Debug, Clone)]
pub(crate) struct RawActiveExtracurricular {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub schedules: Vec<AcademicPublicScheduleDto>,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct RawAcademicPublicSummary {
    pub academic_year: Option<RawActiveAcademicYear>,
    pub active_curricula: Vec<RawActiveCurriculum>,
    pub grade_academic_years: Vec<RawGradeAcademicYear>,
    pub subject_places: Vec<SubjectPlaceRow>,
    pub classrooms: Vec<RawActiveClassroom>,
    pub extracurriculars: Vec<RawActiveExtracurricular>,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AcademicPublicYearDto {
    pub name: String,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AcademicPublicSubjectDto {
    pub code: Option<String>,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AcademicPublicSubjectGroupDto {
    pub label: Option<String>,
    pub subjects: Vec<AcademicPublicSubjectDto>,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AcademicPublicGradeDto {
    pub id: Uuid,
    pub name: String,
    pub level: i32,
    pub curriculum_name: Option<String>,
    pub subject_groups: Vec<AcademicPublicSubjectGroupDto>,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AcademicPublicScheduleDto {
    #[schema(minimum = 1, maximum = 7)]
    pub day_of_week: i32,
    #[schema(example = "08:00")]
    pub start_time: String,
    #[schema(example = "10:00")]
    pub end_time: String,
    pub place: Option<String>,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AcademicPublicExtracurricularDto {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub schedules: Vec<AcademicPublicScheduleDto>,
}

#[derive(Debug, Clone, Default, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AcademicPublicSummaryDto {
    pub academic_year: Option<AcademicPublicYearDto>,
    pub curricula: Vec<String>,
    pub primary_curriculum_name: Option<String>,
    pub classroom_count: i64,
    pub classrooms: Vec<String>,
    pub subject_count: i64,
    pub grades: Vec<AcademicPublicGradeDto>,
    pub extracurriculars: Vec<AcademicPublicExtracurricularDto>,
    pub achievements: Vec<AcademicPublicAchievementDto>,
    pub timetable: Vec<AcademicPublicTimetableDto>,
    pub calendar: Vec<AcademicPublicCalendarEntryDto>,
}
