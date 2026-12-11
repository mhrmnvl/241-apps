use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::questions::content::{ChoiceKey, QuestionContent, QuestionType};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ItemResolution {
    #[default]
    Normal,
    BonusAll,
    KeyOverride,
}

impl ItemResolution {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Normal => "NORMAL",
            Self::BonusAll => "BONUS_ALL",
            Self::KeyOverride => "KEY_OVERRIDE",
        }
    }

    pub fn parse_db(raw: &str) -> Result<Self, ExamError> {
        match raw {
            "NORMAL" => Ok(Self::Normal),
            "BONUS_ALL" => Ok(Self::BonusAll),
            "KEY_OVERRIDE" => Ok(Self::KeyOverride),
            other => Err(ExamError::internal(format!(
                "invalid item resolution: {other}"
            ))),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(untagged)]
pub enum AnswerPayload {
    Key { key: ChoiceKey },
    Keys { keys: Vec<ChoiceKey> },
    Value { value: bool },
    Text { text: String },
}

#[derive(Debug, Clone)]
pub struct PaperSource {
    pub question_id: Uuid,
    pub question_type: QuestionType,
    pub body_html: String,
    pub content: QuestionContent,
    pub points: f64,
    pub position: Option<i32>,
    pub resolution: ItemResolution,
    pub override_content: Option<QuestionContent>,
}

#[derive(Debug, Clone)]
pub struct ExamAnswerForScoring {
    pub id: Uuid,
    pub question_id: Uuid,
    pub answer: AnswerPayload,
    pub score: Option<f64>,
    pub graded_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ScoredAnswer {
    pub answer_id: Uuid,
    pub score: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SessionResult {
    pub scores: Vec<ScoredAnswer>,
    pub raw_score: f64,
    pub max_score: f64,
    pub pending_manual: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct QuestionVersion {
    pub id: Uuid,
    pub question_id: Uuid,
    pub number: i32,
    pub body_html: String,
    pub content: QuestionContent,
    pub points: f64,
    pub created_by_id: Uuid,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct QuestionDetail {
    pub id: Uuid,
    pub package_id: Uuid,
    pub copied_from_question_id: Option<Uuid>,
    pub copied_from_version: Option<i32>,
    pub subject_id: Uuid,
    pub grade_id: Uuid,
    pub author_employee_id: Uuid,
    pub question_type: QuestionType,
    pub current_version: i32,
    pub revision: i32,
    pub created_by_id: Uuid,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub current: QuestionVersion,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct QuestionPin {
    pub question_id: Uuid,
    pub number: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PinnedQuestion {
    pub question_id: Uuid,
    pub copied_from_question_id: Option<Uuid>,
    pub current_version: i32,
    pub number: i32,
    pub question_type: QuestionType,
    pub body_html: String,
    pub content: QuestionContent,
    pub points: f64,
}

#[derive(Debug, Clone)]
pub struct NewQuestionInput {
    pub package_id: Uuid,
    pub subject_id: Uuid,
    pub grade_id: Uuid,
    pub author_employee_id: Uuid,
    pub question_type: QuestionType,
    pub created_by_id: Uuid,
    pub body_html: String,
    pub content: QuestionContent,
    pub points: f64,
    pub copied_from_question_id: Option<Uuid>,
    pub copied_from_version: Option<i32>,
}

#[derive(Debug, Clone)]
pub struct VersionFields {
    pub body_html: String,
    pub content: QuestionContent,
    pub points: f64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LabelledPair {
    pub subject_id: Uuid,
    pub subject_name: Option<String>,
    pub grade_id: Uuid,
    pub grade_level: Option<i32>,
    pub grade_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuestionScopeView {
    pub all: bool,
    pub employee_id: Option<Uuid>,
    pub pairs: Vec<LabelledPair>,
}
