use jiff::Timestamp;
use platform_core::error::Refusal;
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::exam_activities::ExamOfflineKind;
use crate::modules::exam_offline::domain::{
    OfflineImportRejection, OfflineImportResult, OfflineImportSkip, OfflineImportSkipReason,
    OfflinePublicationCounts, OfflinePublicationStatus, OfflineRosterRow, OfflineScheduleRow,
    OfflineStudentStatus,
};
use crate::shared::policy::ExamType;

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct OfflineScheduleRowDto {
    pub schedule_id: Uuid,
    pub activity_id: Uuid,
    pub semester_id: Uuid,
    pub exam_type: ExamType,
    pub subject_name: Option<String>,
    pub classroom_name: Option<String>,
    pub offline_kind: ExamOfflineKind,
    pub max_score: f64,
    pub starts_at: Timestamp,
    pub ends_at: Timestamp,
    pub registered: usize,
    pub scored: usize,
    pub absent: usize,
    pub missing: usize,
    pub published: usize,
}

impl From<OfflineScheduleRow> for OfflineScheduleRowDto {
    fn from(r: OfflineScheduleRow) -> Self {
        Self {
            schedule_id: r.schedule_id,
            activity_id: r.activity_id,
            semester_id: r.semester_id,
            exam_type: r.exam_type,
            subject_name: r.subject_name,
            classroom_name: r.classroom_name,
            offline_kind: r.offline_kind,
            max_score: r.max_score,
            starts_at: r.starts_at,
            ends_at: r.ends_at,
            registered: r.registered,
            scored: r.scored,
            absent: r.absent,
            missing: r.missing,
            published: r.published,
        }
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct OfflineRosterRowDto {
    pub student_id: Uuid,
    pub participant_number: Option<String>,
    pub name: Option<String>,
    pub status: OfflineStudentStatus,
    pub raw_score: Option<f64>,
    pub note: Option<String>,
    pub publication: Option<OfflinePublicationStatus>,
}

impl From<OfflineRosterRow> for OfflineRosterRowDto {
    fn from(r: OfflineRosterRow) -> Self {
        Self {
            student_id: r.student_id,
            participant_number: r.participant_number,
            name: r.name,
            status: r.status,
            raw_score: r.raw_score,
            note: r.note,
            publication: r.publication,
        }
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct OfflineImportRejectionDto {
    pub row: usize,
    pub participant_number: Option<String>,
    pub refusal: Refusal,
}

impl From<OfflineImportRejection> for OfflineImportRejectionDto {
    fn from(r: OfflineImportRejection) -> Self {
        Self {
            row: r.row,
            participant_number: r.participant_number,
            refusal: r.refusal,
        }
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct OfflineImportSkipDto {
    pub row: usize,
    pub participant_number: Option<String>,
    pub reason: OfflineImportSkipReason,
}

impl From<OfflineImportSkip> for OfflineImportSkipDto {
    fn from(s: OfflineImportSkip) -> Self {
        Self {
            row: s.row,
            participant_number: s.participant_number,
            reason: s.reason,
        }
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct OfflineImportResultDto {
    pub saved: usize,
    pub rejected: Vec<OfflineImportRejectionDto>,
    pub skipped: Vec<OfflineImportSkipDto>,
}

impl From<OfflineImportResult> for OfflineImportResultDto {
    fn from(r: OfflineImportResult) -> Self {
        Self {
            saved: r.saved,
            rejected: r.rejected.into_iter().map(Into::into).collect(),
            skipped: r.skipped.into_iter().map(Into::into).collect(),
        }
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct OfflinePublicationCountsDto {
    pub queued: usize,
    pub missing: usize,
    pub absent: usize,
}

impl From<OfflinePublicationCounts> for OfflinePublicationCountsDto {
    fn from(c: OfflinePublicationCounts) -> Self {
        Self {
            queued: c.queued,
            missing: c.missing,
            absent: c.absent,
        }
    }
}
