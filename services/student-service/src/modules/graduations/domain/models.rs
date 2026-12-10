use chrono::{DateTime, NaiveDate, NaiveTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

pub(crate) fn graduation_date_to_utc(date: Option<NaiveDate>) -> Option<DateTime<Utc>> {
    date.map(|day| DateTime::from_naive_utc_and_offset(day.and_time(NaiveTime::MIN), Utc))
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct GraduationYearDto {
    pub id: Uuid,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct GraduationPreviousHoldDto {
    pub academic_year_id: Uuid,
    pub academic_year_name: String,
    pub reason: String,
    pub decided_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct GraduationCandidateDto {
    pub student_id: Uuid,
    pub student_name: String,
    pub nis: String,
    pub classroom_id: Uuid,
    pub classroom_name: String,
    pub grade_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub previous_hold: Option<GraduationPreviousHoldDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct GraduationCandidateListDto {
    pub academic_year: Option<GraduationYearDto>,
    pub final_grade_name: Option<String>,
    pub students: Vec<GraduationCandidateDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct GraduationHoldDto {
    pub id: Uuid,
    pub student_id: Uuid,
    pub student_name: String,
    pub nis: String,
    pub academic_year_id: Uuid,
    pub academic_year_name: String,
    pub reason: String,
    pub decided_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct BulkGraduationResultDto {
    pub graduated: usize,
    pub skipped: usize,
    pub held: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct GraduationStudentProfileDto {
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct GraduationStudentUserDto {
    pub id: Uuid,
    pub identifier: String,
    pub is_active: bool,
    pub profile: Option<GraduationStudentProfileDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct GraduationStudentDto {
    pub id: Uuid,
    pub user_id: Uuid,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<GraduationStudentUserDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StudentGraduationDto {
    pub id: Uuid,
    pub student_id: Uuid,
    pub academic_year_id: Uuid,
    pub graduation_date: Option<NaiveDate>,
    pub certificate_no: Option<String>,
    pub note: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub student: Option<GraduationStudentDto>,
    pub academic_year: Option<GraduationYearDto>,
}
