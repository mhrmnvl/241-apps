use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::platform::student_identity::ParentContactDto;
use crate::shared::types::{
    CocurricularLevel, PredicateLetter, PrintSchoolHeader, PromotionStatus,
};

#[derive(Debug, Clone, Copy, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct HomeroomSemesterQuery {
    pub semester_id: Option<Uuid>,
}

#[derive(Debug, Clone, Copy, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct HomeroomClassroomsQuery {
    pub semester_id: Option<Uuid>,
    pub mine_only: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct HomeroomExtracurricularDto {
    pub name: String,
    #[serde(default)]
    pub score: Option<f64>,
    #[serde(default)]
    pub grade: Option<PredicateLetter>,
    #[serde(default)]
    pub description: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct HomeroomAchievementDto {
    pub name: String,
    pub note: String,
    pub level: Option<String>,
    pub rank: Option<String>,
    pub field: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct HomeroomCocurricularDto {
    pub dimension: String,
    pub level: CocurricularLevel,
    pub predicate: String,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct HomeroomStudentDto {
    pub enrollment_id: Uuid,
    pub student_name: Option<String>,
    pub student_nis: Option<String>,
    pub student_nisn: Option<String>,
    pub gender: Option<String>,
    pub birth_place: Option<String>,
    pub birth_date: Option<String>,
    pub parent_contacts: Vec<ParentContactDto>,
    pub achievements: Vec<HomeroomAchievementDto>,
    pub cocurriculars: Vec<HomeroomCocurricularDto>,
    pub extracurriculars: Vec<HomeroomExtracurricularDto>,
    pub worship_conduct: Option<PredicateLetter>,
    pub moral_conduct: Option<PredicateLetter>,
    pub diligence: Option<PredicateLetter>,
    pub discipline: Option<PredicateLetter>,
    pub neatness: Option<PredicateLetter>,
    pub cleanliness: Option<PredicateLetter>,
    pub sick_days: i32,
    pub excused_days: i32,
    pub absent_days: i32,
    pub homeroom_note: Option<String>,
    pub cocurricular_note: Option<String>,
    pub promotion_status: Option<PromotionStatus>,
    pub promotion_target: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct HomeroomDataDto {
    pub classroom_id: Uuid,
    pub semester_id: Uuid,
    pub is_even_semester: bool,
    pub is_locked: bool,
    pub cocurricular_activity_count: i64,
    pub students: Vec<HomeroomStudentDto>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct HomeroomStudentInput {
    pub enrollment_id: Uuid,
    #[serde(default)]
    pub extracurriculars: Vec<HomeroomExtracurricularDto>,
    #[serde(default)]
    pub worship_conduct: Option<PredicateLetter>,
    #[serde(default)]
    pub moral_conduct: Option<PredicateLetter>,
    #[serde(default)]
    pub diligence: Option<PredicateLetter>,
    #[serde(default)]
    pub discipline: Option<PredicateLetter>,
    #[serde(default)]
    pub neatness: Option<PredicateLetter>,
    #[serde(default)]
    pub cleanliness: Option<PredicateLetter>,
    #[serde(default)]
    pub sick_days: Option<i32>,
    #[serde(default)]
    pub excused_days: Option<i32>,
    #[serde(default)]
    pub absent_days: Option<i32>,
    #[serde(default)]
    pub homeroom_note: Option<String>,
    #[serde(default)]
    pub cocurricular_note: Option<String>,
    #[serde(default)]
    pub promotion_status: Option<PromotionStatus>,
    #[serde(default)]
    pub promotion_target: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SaveHomeroomDataRequest {
    pub students: Vec<HomeroomStudentInput>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SaveHomeroomDataResponse {
    pub saved: i64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
#[expect(
    clippy::struct_field_names,
    reason = "matches camelCase wire schema sickDays/excusedDays/absentDays"
)]
pub(crate) struct AbsenceTotalsDto {
    pub sick_days: i32,
    pub excused_days: i32,
    pub absent_days: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LeggerSubjectDto {
    pub subject_id: Uuid,
    pub name: String,
    pub code: Option<String>,
    pub group: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LeggerStudentDto {
    pub enrollment_id: Uuid,
    pub student_name: Option<String>,
    pub student_nis: Option<String>,
    pub scores: BTreeMap<Uuid, f64>,
    pub total: f64,
    pub average: Option<f64>,
    pub rank: Option<i32>,
    pub absence: AbsenceTotalsDto,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LeggerDto {
    pub classroom_id: Uuid,
    pub semester_id: Uuid,
    pub class_name: String,
    pub semester_name: String,
    pub academic_year_name: String,
    pub school: PrintSchoolHeader,
    pub subjects: Vec<LeggerSubjectDto>,
    pub students: Vec<LeggerStudentDto>,
}
