use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::modules::cases::{CaseCategory, CaseSource, CaseStatus};
use crate::modules::ethics::EthicsSeverity;
use crate::modules::gate_passes::{GatePassDirection, GatePassReasonCategory, GatePassStatus};
use crate::modules::incidents::{IncidentKind, IncidentStatus};
use crate::modules::letters::{LetterStatus, LetterSubjectKind, LetterType};

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StudentProfileQuery {
    pub semester_id: Option<Uuid>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StudentWarningHistoryItemDto {
    pub id: Uuid,
    pub letter_number: Option<String>,
    pub warning_level: Option<i16>,
    pub status: LetterStatus,
    pub letter_date: NaiveDate,
    pub academic_year_label: Option<String>,
    pub subject: String,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StudentProfileIncidentDto {
    pub id: Uuid,
    pub kind: IncidentKind,
    pub semester_id: Option<Uuid>,
    pub ethics_rule_id: Option<Uuid>,
    pub ethics_rule_code: Option<String>,
    pub ethics_rule_article: Option<String>,
    pub ethics_rule_title: Option<String>,
    pub occurred_on: NaiveDate,
    pub occurred_time: Option<String>,
    pub severity: EthicsSeverity,
    pub points: i32,
    pub summary: String,
    pub location: Option<String>,
    pub action_taken: Option<String>,
    pub status: IncidentStatus,
    pub evidence_count: i64,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StudentProfileCaseDto {
    pub id: Uuid,
    pub case_number: String,
    pub semester_id: Option<Uuid>,
    pub category: CaseCategory,
    pub source: CaseSource,
    pub title: String,
    pub summary: Option<String>,
    pub status: CaseStatus,
    pub assigned_counselor_user_id: Option<Uuid>,
    pub assigned_counselor_name: Option<String>,
    pub opened_on: NaiveDate,
    pub closed_on: Option<NaiveDate>,
    pub session_count: i64,
    pub incident_count: i64,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StudentProfileLetterDto {
    pub id: Uuid,
    pub letter_type: LetterType,
    pub warning_level: Option<i16>,
    pub status: LetterStatus,
    pub semester_id: Option<Uuid>,
    pub academic_year_label: Option<String>,
    pub letter_number: Option<String>,
    pub letter_date: NaiveDate,
    pub subject: String,
    pub subject_kind: LetterSubjectKind,
    pub incident_id: Option<Uuid>,
    pub case_id: Option<Uuid>,
    pub activity_id: Option<Uuid>,
    pub has_signed_archive: bool,
    pub issued_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StudentProfileGatePassDto {
    pub id: Uuid,
    pub pass_number: String,
    pub semester_id: Option<Uuid>,
    pub pass_date: NaiveDate,
    pub direction: GatePassDirection,
    pub reason_category: GatePassReasonCategory,
    pub reason: String,
    pub departure_time: String,
    pub expected_return_time: Option<String>,
    pub actual_return_time: Option<String>,
    pub status: GatePassStatus,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StudentGuidanceProfileDto {
    pub student_id: Uuid,
    pub student_user_id: Option<Uuid>,
    pub student_nis: Option<String>,
    pub student_name: String,
    pub classroom_name: Option<String>,
    pub semester_id: Option<Uuid>,
    pub active_academic_year_label: Option<String>,
    pub violation_count: i64,
    pub tardiness_count: i64,
    pub semester_points: i64,
    pub cumulative_points: i64,
    pub active_warning_level: Option<i16>,
    pub warning_history: Vec<StudentWarningHistoryItemDto>,
    pub incidents: Vec<StudentProfileIncidentDto>,
    pub cases: Vec<StudentProfileCaseDto>,
    pub letters: Vec<StudentProfileLetterDto>,
    pub gate_passes: Vec<StudentProfileGatePassDto>,
}
