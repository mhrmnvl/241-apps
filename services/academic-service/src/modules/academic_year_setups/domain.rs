use crate::shared::day::Day;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

#[derive(Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(super) struct AcademicYearSetupQuery {
    pub source_academic_year_id: Uuid,
}

#[derive(Clone, Copy, Deserialize, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(super) enum SetupPart {
    Curricula,
    HomeroomTeachers,
    TeachingAssignments,
    Schedules,
}

#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct CopyAcademicYearSetupRequest {
    pub source_academic_year_id: Uuid,
    pub part: SetupPart,
    pub is_preview: bool,
}

#[derive(Serialize, ToSchema, Default)]
#[serde(rename_all = "camelCase")]
pub(super) struct SetupCopyResultDto {
    pub created: i64,
    pub skipped: i64,
    pub refused: Vec<SetupRefusalDto>,
}

impl SetupCopyResultDto {
    pub(super) fn record(&mut self, created: bool) {
        if created {
            self.created += 1;
        } else {
            self.skipped += 1;
        }
    }
}

#[derive(Serialize, ToSchema, Default)]
#[serde(rename_all = "camelCase")]
pub(super) struct SetupRefusalDto {
    pub reason: &'static str,
    pub classroom_code: String,
    pub subject_name: Option<String>,
    pub teacher_name: Option<String>,
    pub day: Option<Day>,
    pub lesson: Option<String>,
}

#[derive(Serialize, ToSchema)]
pub(super) struct SetupProgressDto {
    pub source: i64,
    pub target: i64,
    pub missing: i64,
}

#[derive(Serialize, ToSchema)]
pub(super) struct SetupEnrollmentsDto {
    pub source: i64,
    pub target: i64,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct AcademicYearSetupDto {
    pub semesters: SetupProgressDto,
    pub classrooms: SetupProgressDto,
    pub curricula: SetupProgressDto,
    pub curriculum_subjects: SetupProgressDto,
    pub grades_without_curriculum: i64,
    pub enrollments: Option<SetupEnrollmentsDto>,
    pub homeroom_teachers: SetupProgressDto,
    pub teaching_assignments: SetupProgressDto,
    pub schedules: SetupProgressDto,
}

#[derive(Clone, Copy)]
pub(super) struct Years {
    pub source: Uuid,
    pub target: Uuid,
}
