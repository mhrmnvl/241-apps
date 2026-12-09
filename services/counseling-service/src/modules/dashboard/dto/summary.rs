use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::modules::activities::{ActivityCategory, ActivityStatus};
use crate::modules::letters::LetterType;

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DashboardSummaryQuery {
    pub semester_id: Option<Uuid>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LetterTypeCountDto {
    pub letter_type: LetterType,
    pub count: i64,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DashboardActivityItemDto {
    pub id: Uuid,
    pub title: String,
    pub category: ActivityCategory,
    pub semester_id: Option<Uuid>,
    pub academic_year_label: Option<String>,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub location: Option<String>,
    pub pic_name_snapshot: Option<String>,
    pub participant_count: Option<i32>,
    pub status: ActivityStatus,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AttentionStudentDto {
    pub student_id: Uuid,
    pub student_nis: Option<String>,
    pub student_name: String,
    pub classroom_name: Option<String>,
    pub violation_count: i64,
    pub tardiness_count: i64,
    pub total_points: i64,
    pub active_warning_level: Option<i16>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CounselingDashboardSummaryDto {
    pub semester_id: Option<Uuid>,
    pub academic_year_label: Option<String>,
    pub open_incidents_count: i64,
    pub monthly_tardiness_count: i64,
    pub active_cases_count: i64,
    pub issued_letters_count: i64,
    pub issued_letters_by_type: Vec<LetterTypeCountDto>,
    pub students_currently_out_count: i64,
    pub recent_activities: Vec<DashboardActivityItemDto>,
    pub attention_students: Vec<AttentionStudentDto>,
}
