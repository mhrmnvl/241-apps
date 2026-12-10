use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::exam_activities::{ActivityStatus, ExamDeliveryMode, ExamOfflineKind};
use crate::modules::exam_schedules::ExamLifecycle;
use crate::modules::exam_sessions::domain::MyExamStatus;
use crate::modules::exam_sessions::domain::paper::{PaperChoice, PaperQuestion};
use crate::modules::questions::{AnswerPayload, ChoiceKey, QuestionType};
use crate::modules::seb::SebProof;
use crate::shared::policy::{ExamCategory, ExamPolicy, ExamType};

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct MyExamDto {
    pub id: Uuid,
    pub title: String,
    pub subject_id: Uuid,
    pub subject_name: Option<String>,
    #[serde(rename = "type")]
    pub exam_type: ExamType,
    pub category: ExamCategory,
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
    pub duration_minutes: i32,
    pub min_submit_minutes: i32,
    pub status: MyExamStatus,
    pub session_id: Option<Uuid>,
    pub activity_id: Option<Uuid>,
    pub activity_status: Option<ActivityStatus>,
    pub event_id: Option<Uuid>,
    pub event_name: Option<String>,
    pub lifecycle: ExamLifecycle,
    pub room_name: Option<String>,
    pub seat_number: Option<i32>,
    pub participant_number: Option<String>,
    pub makeup: bool,
    pub delivery_mode: ExamDeliveryMode,
    pub has_package: bool,
    pub offline_kind: Option<ExamOfflineKind>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StartSessionRequest {
    #[schema(min_length = 1, max_length = 20)]
    pub access_code: String,
    #[schema(min_length = 1, max_length = 100)]
    pub device_id: String,
    #[serde(default)]
    pub seb: Option<SebProof>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StartedSessionDto {
    pub session_id: Uuid,
    pub deadline: i64,
    pub server_time: i64,
    pub policy: ExamPolicy,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PaperChoiceDto {
    pub key: ChoiceKey,
    pub html: String,
}

impl From<PaperChoice> for PaperChoiceDto {
    fn from(choice: PaperChoice) -> Self {
        Self {
            key: choice.key,
            html: choice.html,
        }
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PaperQuestionDto {
    pub id: Uuid,
    pub number: usize,
    #[serde(rename = "type")]
    pub question_type: QuestionType,
    pub body_html: String,
    pub points: f64,
    pub choices: Option<Vec<PaperChoiceDto>>,
}

impl From<PaperQuestion> for PaperQuestionDto {
    fn from(q: PaperQuestion) -> Self {
        Self {
            id: q.question_id,
            number: q.number,
            question_type: q.question_type,
            body_html: q.body_html,
            points: q.points,
            choices: q
                .choices
                .map(|items| items.into_iter().map(PaperChoiceDto::from).collect()),
        }
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SessionPaperDto {
    pub questions: Vec<PaperQuestionDto>,
    pub started_at: DateTime<Utc>,
    pub min_submit_minutes: i32,
    pub server_time: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SavedAnswerDto {
    pub question_id: Uuid,
    pub answer: AnswerPayload,
}
