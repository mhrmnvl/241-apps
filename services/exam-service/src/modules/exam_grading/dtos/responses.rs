use chrono::{DateTime, Utc};
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::exam_grading::domain::{
    GradingChoice, GradingItem, GradingSchedule, GradingSessionDetail, GradingSessionRow,
    GradingSessionSummary, ScorePublicationStatus, format_schedule_title,
};
use crate::modules::exam_schedules::ExamScheduleKind;
use crate::modules::exam_sessions::ExamSessionStatus;
use crate::modules::questions::{AnswerPayload, QuestionType};
use crate::shared::policy::{ExamCategory, ExamType, category_of};

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct GradingScheduleDto {
    pub id: Uuid,
    pub title: String,
    pub subject_id: Uuid,
    pub classroom_id: Uuid,
    pub classroom_name: Option<String>,
    pub semester_id: Uuid,
    #[serde(rename = "type")]
    pub exam_type: ExamType,
    pub category: ExamCategory,
    pub package_id: Option<Uuid>,
    pub duration_minutes: i32,
    pub kind: ExamScheduleKind,
    pub makeup_of_id: Option<Uuid>,
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
    pub sessions: i64,
    pub awaiting_grading: i64,
    pub graded: i64,
}

impl From<GradingSchedule> for GradingScheduleDto {
    fn from(value: GradingSchedule) -> Self {
        let s = value.schedule;
        Self {
            id: s.id,
            title: format_schedule_title(s.kind, s.package_title.as_deref()),
            subject_id: s.subject_id.unwrap_or_else(Uuid::nil),
            classroom_id: s.classroom_id,
            classroom_name: value.classroom_name,
            semester_id: s.semester_id,
            exam_type: s.exam_type,
            category: category_of(s.exam_type),
            package_id: s.package_id,
            duration_minutes: s.duration_minutes,
            kind: s.kind,
            makeup_of_id: s.makeup_of_id,
            starts_at: s.starts_at,
            ends_at: s.ends_at,
            sessions: value.counts.sessions,
            awaiting_grading: value.counts.awaiting_grading,
            graded: value.counts.graded,
        }
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct GradingSessionRowDto {
    pub session_id: Option<Uuid>,
    pub student_id: Uuid,
    pub student_name: Option<String>,
    pub student_nis: Option<String>,
    pub participant_number: Option<String>,
    pub status: Option<ExamSessionStatus>,
    pub submitted_at: Option<DateTime<Utc>>,
    pub raw_score: Option<f64>,
    pub max_score: Option<f64>,
    pub awaiting_grading: bool,
    pub violation_count: i32,
    pub publication: Option<ScorePublicationStatus>,
    pub makeup: bool,
}

impl From<GradingSessionRow> for GradingSessionRowDto {
    fn from(r: GradingSessionRow) -> Self {
        Self {
            session_id: r.session_id,
            student_id: r.student_id,
            student_name: r.student_name,
            student_nis: r.student_nis,
            participant_number: r.participant_number,
            status: r.status,
            submitted_at: r.submitted_at,
            raw_score: r.raw_score,
            max_score: r.max_score,
            awaiting_grading: r.awaiting_grading,
            violation_count: r.violation_count,
            publication: r.publication,
            makeup: r.makeup,
        }
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct GradingChoiceDto {
    pub key: String,
    pub html: String,
}

impl From<GradingChoice> for GradingChoiceDto {
    fn from(c: GradingChoice) -> Self {
        Self {
            key: c.key,
            html: c.html,
        }
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct GradingItemDto {
    pub question_id: Uuid,
    pub number: usize,
    #[serde(rename = "type")]
    pub question_type: QuestionType,
    pub manual: bool,
    pub body_html: String,
    pub points: f64,
    pub guide_html: Option<String>,
    pub accepted_answers: Option<Vec<String>>,
    pub choices: Option<Vec<GradingChoiceDto>>,
    pub correct_keys: Option<Vec<String>>,
    pub correct_value: Option<bool>,
    pub answer: Option<AnswerPayload>,
    pub score: Option<f64>,
    pub note: Option<String>,
    pub graded_at: Option<DateTime<Utc>>,
    pub needs_grading: bool,
}

impl From<GradingItem> for GradingItemDto {
    fn from(i: GradingItem) -> Self {
        Self {
            question_id: i.question_id,
            number: i.number,
            question_type: i.question_type,
            manual: i.manual,
            body_html: i.body_html,
            points: i.points,
            guide_html: i.guide_html,
            accepted_answers: i.accepted_answers,
            choices: i.choices.map(|v| v.into_iter().map(Into::into).collect()),
            correct_keys: i.correct_keys,
            correct_value: i.correct_value,
            answer: i.answer,
            score: i.score,
            note: i.note,
            graded_at: i.graded_at,
            needs_grading: i.needs_grading,
        }
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct GradingSessionSummaryDto {
    pub session_id: Uuid,
    pub schedule_id: Uuid,
    pub student_id: Uuid,
    pub student_name: Option<String>,
    pub student_nis: Option<String>,
    pub participant_number: Option<String>,
    pub status: ExamSessionStatus,
    pub raw_score: Option<f64>,
    pub max_score: Option<f64>,
}

impl From<GradingSessionSummary> for GradingSessionSummaryDto {
    fn from(s: GradingSessionSummary) -> Self {
        Self {
            session_id: s.session_id,
            schedule_id: s.schedule_id,
            student_id: s.student_id,
            student_name: s.student_name,
            student_nis: s.student_nis,
            participant_number: s.participant_number,
            status: s.status,
            raw_score: s.raw_score,
            max_score: s.max_score,
        }
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct GradingSessionDetailDto {
    pub session: GradingSessionSummaryDto,
    pub items: Vec<GradingItemDto>,
}

impl From<GradingSessionDetail> for GradingSessionDetailDto {
    fn from(d: GradingSessionDetail) -> Self {
        Self {
            session: d.session.into(),
            items: d.items.into_iter().map(Into::into).collect(),
        }
    }
}
