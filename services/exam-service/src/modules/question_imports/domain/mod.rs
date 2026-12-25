pub(super) mod content;
pub(super) mod inline_latex;
pub(super) mod validate;
pub(super) mod vertical_lines;

use platform_core::error::Refusal;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use utoipa::ToSchema;

use crate::modules::questions::QuestionType;

pub(super) use content::{build_import_content, count_warnings, parse_points, parse_question_type};

pub(super) const IMPORT_MAX_QUESTIONS: usize = 500;
pub(super) const IMPORT_MAX_IMAGES: usize = 100;
pub(super) const IMPORT_MAX_IMAGE_BYTES: usize = 20 * 1024 * 1024;
pub(super) const TEMPLATE_VERSION: i32 = 2;

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SheetIdentity {
    pub version: Option<i32>,
    pub teacher_name: String,
    pub nik: String,
    pub subject_name: String,
    pub grade_level: Option<i32>,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct ParsedQuestion {
    pub row: usize,
    pub question_type: QuestionType,
    pub body_html: String,
    pub content: Value,
    pub points: f64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ImportRowIssue {
    pub row: usize,
    pub refusal: Refusal,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub(super) struct ImportSheet {
    pub identity: SheetIdentity,
    pub questions: Vec<ParsedQuestion>,
    pub errors: Vec<ImportRowIssue>,
    pub warnings: Vec<Refusal>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub(super) struct ParseResult {
    pub questions: Vec<ParsedQuestion>,
    pub errors: Vec<ImportRowIssue>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub struct TypeCounts {
    pub multiple_choice: usize,
    pub multiple_response: usize,
    pub true_false: usize,
    pub short_answer: usize,
    pub essay: usize,
}

impl TypeCounts {
    pub const STANDARD: Self = Self {
        multiple_choice: 20,
        multiple_response: 10,
        true_false: 10,
        short_answer: 0,
        essay: 5,
    };

    pub const fn get(&self, q_type: QuestionType) -> usize {
        match q_type {
            QuestionType::MultipleChoice => self.multiple_choice,
            QuestionType::MultipleResponse => self.multiple_response,
            QuestionType::TrueFalse => self.true_false,
            QuestionType::ShortAnswer => self.short_answer,
            QuestionType::Essay => self.essay,
        }
    }

    pub fn add_one(&mut self, q_type: QuestionType) {
        match q_type {
            QuestionType::MultipleChoice => self.multiple_choice += 1,
            QuestionType::MultipleResponse => self.multiple_response += 1,
            QuestionType::TrueFalse => self.true_false += 1,
            QuestionType::ShortAnswer => self.short_answer += 1,
            QuestionType::Essay => self.essay += 1,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub struct TypePoints {
    pub multiple_choice: f64,
    pub multiple_response: f64,
    pub true_false: f64,
    pub short_answer: f64,
    pub essay: f64,
}

impl TypePoints {
    pub fn add(&mut self, q_type: QuestionType, points: f64) {
        match q_type {
            QuestionType::MultipleChoice => self.multiple_choice += points,
            QuestionType::MultipleResponse => self.multiple_response += points,
            QuestionType::TrueFalse => self.true_false += points,
            QuestionType::ShortAnswer => self.short_answer += points,
            QuestionType::Essay => self.essay += points,
        }
    }
}
