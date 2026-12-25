use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub(crate) struct RawActiveAcademicYear {
    pub name: String,
}

#[derive(Debug, Clone)]
pub(crate) struct RawActiveCurriculum {
    pub name: String,
}

#[derive(Debug, Clone)]
pub(crate) struct RawActiveSubject {
    pub id: Uuid,
    pub code: Option<String>,
    pub name: String,
    pub is_deleted: bool,
}

#[derive(Debug, Clone)]
pub(crate) struct RawCurriculumSubject {
    pub subject_id: Uuid,
    pub is_deleted: bool,
    pub subject: RawActiveSubject,
}

#[derive(Debug, Clone)]
pub(crate) struct RawGradeCurriculum {
    pub name: String,
    pub is_active: bool,
    pub is_deleted: bool,
    pub curriculum_subjects: Vec<RawCurriculumSubject>,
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
pub(crate) struct RawGradeSubjectLayout {
    pub grade_id: Uuid,
    pub subject_id: Uuid,
    pub parent_label: Option<String>,
    pub sort_order: i32,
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
}

#[derive(Debug, Clone, Default)]
pub(crate) struct RawAcademicPublicSummary {
    pub academic_year: Option<RawActiveAcademicYear>,
    pub active_curricula: Vec<RawActiveCurriculum>,
    pub grade_academic_years: Vec<RawGradeAcademicYear>,
    pub grade_subject_layouts: Vec<RawGradeSubjectLayout>,
    pub active_subjects: Vec<RawActiveSubject>,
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
pub(crate) struct AcademicPublicExtracurricularDto {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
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
}
