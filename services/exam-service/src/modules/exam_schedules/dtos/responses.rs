use jiff::Timestamp;
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::exam_activities::ExamDeliveryMode;
use crate::modules::exam_schedules::domain::{
    AbsenteeRow, AccessCodeResult, ExamLifecycle, ExamSchedule, ExamScheduleKind,
    ExamScheduleStatus, ExamScheduleView, MakeupReason, MakeupRefusal, ParticipantRow,
    ParticipantStatus,
};
use crate::shared::policy::{ExamCategory, ExamType, category_of};

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ExamScheduleDto {
    pub id: Uuid,
    pub delivery_mode: ExamDeliveryMode,
    pub package_id: Option<Uuid>,
    pub package_title: Option<String>,
    pub subject_id: Option<Uuid>,
    pub classroom_id: Uuid,
    pub classroom_name: Option<String>,
    pub semester_id: Uuid,
    pub event_id: Option<Uuid>,
    pub starts_at: Timestamp,
    pub ends_at: Timestamp,
    pub duration_minutes: i32,
    pub min_submit_minutes: i32,
    #[serde(rename = "type")]
    pub exam_type: ExamType,
    pub category: ExamCategory,
    pub kind: ExamScheduleKind,
    pub makeup_of_id: Option<Uuid>,
    pub activity_id: Option<Uuid>,
    pub status: ExamScheduleStatus,
    pub lifecycle: ExamLifecycle,
    pub created_by_id: Uuid,
    pub has_sessions: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl From<ExamScheduleView> for ExamScheduleDto {
    fn from(value: ExamScheduleView) -> Self {
        let s = value.schedule;
        Self {
            id: s.id,
            delivery_mode: s.delivery_mode,
            package_id: s.package_id,
            package_title: s.package_title,
            subject_id: s.subject_id,
            classroom_id: s.classroom_id,
            classroom_name: value.classroom_name,
            semester_id: s.semester_id,
            event_id: s.event_id,
            starts_at: s.starts_at,
            ends_at: s.ends_at,
            duration_minutes: s.duration_minutes,
            min_submit_minutes: s.min_submit_minutes,
            exam_type: s.exam_type,
            category: category_of(s.exam_type),
            kind: s.kind,
            makeup_of_id: s.makeup_of_id,
            activity_id: s.activity_id,
            status: s.status,
            lifecycle: ExamLifecycle::at(Timestamp::now(), s.starts_at, s.ends_at),
            created_by_id: s.created_by_id,
            has_sessions: value.has_sessions,
            created_at: s.created_at,
            updated_at: s.updated_at,
        }
    }
}

impl From<ExamSchedule> for ExamScheduleDto {
    fn from(schedule: ExamSchedule) -> Self {
        Self::from(ExamScheduleView {
            schedule,
            classroom_name: None,
            has_sessions: false,
        })
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AccessCodeDto {
    #[schema(example = "K7M2QX")]
    pub access_code: String,
    pub rotation: i32,
    pub expires_at: Timestamp,
    pub slot_index: i64,
}

impl From<AccessCodeResult> for AccessCodeDto {
    fn from(value: AccessCodeResult) -> Self {
        Self {
            access_code: value.access_code,
            rotation: value.rotation,
            expires_at: value.expires_at,
            slot_index: value.slot_index,
        }
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AbsenteeDto {
    pub student_id: Uuid,
    pub name: Option<String>,
    pub nis: Option<String>,
    pub eligible: bool,
    pub reason: Option<MakeupRefusal>,
    pub reported_reason: Option<MakeupReason>,
    pub reported_note: Option<String>,
}

impl From<AbsenteeRow> for AbsenteeDto {
    fn from(value: AbsenteeRow) -> Self {
        Self {
            student_id: value.student_id,
            name: value.name,
            nis: value.nis,
            eligible: value.eligibility.is_eligible(),
            reason: value.eligibility.refusal(),
            reported_reason: value.reported_reason,
            reported_note: value.reported_note,
        }
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ParticipantDto {
    pub student_id: Uuid,
    pub name: Option<String>,
    pub nis: Option<String>,
    pub reason: MakeupReason,
    pub note: Option<String>,
    pub status: ParticipantStatus,
}

impl From<ParticipantRow> for ParticipantDto {
    fn from(value: ParticipantRow) -> Self {
        Self {
            student_id: value.student_id,
            name: value.name,
            nis: value.nis,
            reason: value.reason,
            note: value.note,
            status: value.status,
        }
    }
}
