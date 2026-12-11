use chrono::{DateTime, Utc};
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::questions::content::{QuestionContent, QuestionType};
use crate::modules::questions::domain::{
    LabelledPair, QuestionDetail, QuestionScopeView, QuestionVersion,
};

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct QuestionVersionDto {
    pub id: Uuid,
    pub question_id: Uuid,
    pub number: i32,
    pub body_html: String,
    pub content: QuestionContent,
    pub points: f64,
    pub created_by_id: Uuid,
    pub created_at: DateTime<Utc>,
}

impl From<QuestionVersion> for QuestionVersionDto {
    fn from(v: QuestionVersion) -> Self {
        Self {
            id: v.id,
            question_id: v.question_id,
            number: v.number,
            body_html: v.body_html,
            content: v.content,
            points: v.points,
            created_by_id: v.created_by_id,
            created_at: v.created_at,
        }
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct QuestionDetailDto {
    pub id: Uuid,
    pub subject_id: Uuid,
    pub grade_id: Uuid,
    pub author_employee_id: Uuid,
    #[serde(rename = "type")]
    pub question_type: QuestionType,
    pub package_id: Uuid,
    pub copied_from_question_id: Option<Uuid>,
    pub current_version: i32,
    pub revision: i32,
    pub created_by_id: Uuid,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub current: QuestionVersionDto,
}

impl From<QuestionDetail> for QuestionDetailDto {
    fn from(q: QuestionDetail) -> Self {
        Self {
            id: q.id,
            subject_id: q.subject_id,
            grade_id: q.grade_id,
            author_employee_id: q.author_employee_id,
            question_type: q.question_type,
            package_id: q.package_id,
            copied_from_question_id: q.copied_from_question_id,
            current_version: q.current_version,
            revision: q.revision,
            created_by_id: q.created_by_id,
            created_at: q.created_at,
            updated_at: q.updated_at,
            current: QuestionVersionDto::from(q.current),
        }
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ScopePairDto {
    pub subject_id: Uuid,
    pub subject_name: Option<String>,
    pub grade_id: Uuid,
    pub grade_level: Option<i32>,
    pub grade_name: Option<String>,
}

impl From<LabelledPair> for ScopePairDto {
    fn from(pair: LabelledPair) -> Self {
        Self {
            subject_id: pair.subject_id,
            subject_name: pair.subject_name,
            grade_id: pair.grade_id,
            grade_level: pair.grade_level,
            grade_name: pair.grade_name,
        }
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct QuestionScopeDto {
    pub all: bool,
    pub employee_id: Option<Uuid>,
    pub pairs: Vec<ScopePairDto>,
}

impl From<QuestionScopeView> for QuestionScopeDto {
    fn from(view: QuestionScopeView) -> Self {
        Self {
            all: view.all,
            employee_id: view.employee_id,
            pairs: view.pairs.into_iter().map(ScopePairDto::from).collect(),
        }
    }
}
