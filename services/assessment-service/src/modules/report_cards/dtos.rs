use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::dtos_enrollment::ReportCardEnrollmentDto;
use super::repo::snapshot::ReportCardSnapshotSections;
use crate::shared::rapor_types::{
    PrintedAbsenceDto, PrintedAchievementDto, PrintedCocurricularDto, PrintedExtracurricularDto,
    PrintedPersonalityDto,
};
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
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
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
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub subjects: Vec<ReportCardSubjectDto>,
    pub enrollment: Option<ReportCardEnrollmentDto>,
    pub attendance: ReportCardAttendanceDto,
    #[serde(default)]
    pub personality: Vec<PrintedPersonalityDto>,
    #[serde(default)]
    pub extracurriculars: Vec<PrintedExtracurricularDto>,
    #[serde(default)]
    pub cocurriculars: Vec<PrintedCocurricularDto>,
    #[serde(default)]
    pub cocurricular_note: Option<String>,
    #[serde(default)]
    pub achievements: Vec<PrintedAchievementDto>,
    #[serde(default)]
    pub class_size: Option<usize>,
    #[serde(default)]
    pub promotion: Option<String>,
}

impl ReportCardDetailDto {
    pub(crate) fn from_card(
        card: ReportCardDto,
        fallback_attendance: ReportCardAttendanceDto,
        snapshot: Option<ReportCardSnapshotSections>,
    ) -> Self {
        let sections = snapshot.unwrap_or_default();
        let attendance =
            sections
                .absence
                .map_or(fallback_attendance, |abs| ReportCardAttendanceDto {
                    sick: i64::from(abs.sick_days),
                    excused: i64::from(abs.excused_days),
                    absent: i64::from(abs.absent_days),
                });
        Self {
            id: card.id,
            enrollment_id: card.enrollment_id,
            total_average: card.total_average,
            rank: card.rank,
            employee_note: card.employee_note.or(sections.homeroom_note),
            is_published: card.is_published,
            created_at: card.created_at,
            updated_at: card.updated_at,
            subjects: card.subjects,
            enrollment: card.enrollment,
            attendance,
            personality: sections.personality,
            extracurriculars: sections.extracurriculars,
            cocurriculars: sections.cocurriculars,
            cocurricular_note: sections.cocurricular_note,
            achievements: sections.achievements,
            class_size: sections.class_size,
            promotion: sections.promotion,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MyLearningSummaryDto {
    pub semester_id: Option<Uuid>,
    pub academic_year_name: Option<String>,
    pub semester_name: Option<String>,
    pub classroom_code: Option<String>,
    pub absence: PrintedAbsenceDto,
    pub personality: Vec<PrintedPersonalityDto>,
    pub homeroom_note: Option<String>,
    pub extracurriculars: Vec<PrintedExtracurricularDto>,
    pub cocurriculars: Vec<PrintedCocurricularDto>,
    pub cocurricular_note: Option<String>,
    pub achievements: Vec<PrintedAchievementDto>,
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
