use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::dtos_enrollment::ReportCardEnrollmentDto;
use crate::shared::types::PredicateLetter;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReportCardAverageDto {
    pub enrollment_id: Uuid,
    pub total_average: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReportCardSubjectDto {
    pub id: Uuid,
    pub report_card_id: Uuid,
    pub subject_id: Uuid,
    pub subject_code: Option<String>,
    pub subject_name: String,
    pub score: f64,
    pub passing_score: i32,
    pub predicate: PredicateLetter,
    pub description: String,
    pub is_complete: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReportCardDto {
    pub id: Uuid,
    pub enrollment_id: Uuid,
    pub total_average: Option<f64>,
    pub rank: Option<i32>,
    pub employee_note: Option<String>,
    pub is_published: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub subjects: Vec<ReportCardSubjectDto>,
    pub enrollment: Option<ReportCardEnrollmentDto>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub(crate) struct ReportCardAttendanceDto {
    #[serde(rename = "SICK")]
    pub sick: i64,
    #[serde(rename = "EXCUSED")]
    pub excused: i64,
    #[serde(rename = "ABSENT")]
    pub absent: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReportCardDetailDto {
    pub id: Uuid,
    pub enrollment_id: Uuid,
    pub total_average: Option<f64>,
    pub rank: Option<i32>,
    pub employee_note: Option<String>,
    pub is_published: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub subjects: Vec<ReportCardSubjectDto>,
    pub enrollment: Option<ReportCardEnrollmentDto>,
    pub attendance: ReportCardAttendanceDto,
}

impl ReportCardDetailDto {
    pub(crate) fn from_card(card: ReportCardDto, attendance: ReportCardAttendanceDto) -> Self {
        Self {
            id: card.id,
            enrollment_id: card.enrollment_id,
            total_average: card.total_average,
            rank: card.rank,
            employee_note: card.employee_note,
            is_published: card.is_published,
            created_at: card.created_at,
            updated_at: card.updated_at,
            subjects: card.subjects,
            enrollment: card.enrollment,
            attendance,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BulkGenerateReportCardDto {
    pub total: usize,
    pub generated: usize,
    pub skipped: usize,
    pub skipped_enrollment_ids: Vec<Uuid>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PublishClassReportCardDto {
    pub total: usize,
    pub published: usize,
    pub already_published: usize,
    pub without_scores: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UnpublishClassReportCardDto {
    pub total: usize,
    pub unpublished: i64,
}
