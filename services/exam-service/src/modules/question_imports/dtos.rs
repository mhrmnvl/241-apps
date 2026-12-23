use platform_core::error::{AppError, Refusal};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::modules::question_imports::domain::{
    ImportRowIssue, SheetIdentity, TypeCounts, TypePoints,
};
use crate::modules::question_imports::templates::{TemplateFormat, TemplateLayout};

const MAX_TEMPLATE_COUNT: i64 = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum TemplateFormatParam {
    Xlsx,
    Docx,
}

impl From<TemplateFormatParam> for TemplateFormat {
    fn from(value: TemplateFormatParam) -> Self {
        match value {
            TemplateFormatParam::Xlsx => Self::Xlsx,
            TemplateFormatParam::Docx => Self::Docx,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum TemplateLayoutParam {
    Table,
    Vertical,
}

impl From<TemplateLayoutParam> for TemplateLayout {
    fn from(value: TemplateLayoutParam) -> Self {
        match value {
            TemplateLayoutParam::Table => Self::Table,
            TemplateLayoutParam::Vertical => Self::Vertical,
        }
    }
}

#[derive(Debug, Clone, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
#[into_params(parameter_in = Query)]
pub struct ImportTemplateQuery {
    pub format: TemplateFormatParam,
    #[serde(default)]
    pub layout: Option<TemplateLayoutParam>,
    #[serde(default)]
    #[param(minimum = 0, maximum = 100)]
    pub multiple_choice: Option<i64>,
    #[serde(default)]
    #[param(minimum = 0, maximum = 100)]
    pub multiple_response: Option<i64>,
    #[serde(default)]
    #[param(minimum = 0, maximum = 100)]
    pub true_false: Option<i64>,
    #[serde(default)]
    #[param(minimum = 0, maximum = 100)]
    pub short_answer: Option<i64>,
    #[serde(default)]
    #[param(minimum = 0, maximum = 100)]
    pub essay: Option<i64>,
}

fn bounded_count(raw: Option<i64>, fallback: usize) -> Result<usize, AppError> {
    let Some(v) = raw else {
        return Ok(fallback);
    };
    if !(0..=MAX_TEMPLATE_COUNT).contains(&v) {
        return Err(AppError::bad_request("FIELD_OUT_OF_RANGE")
            .with("field", "questionsPerSection")
            .with("min", 0)
            .with("max", 100));
    }
    usize::try_from(v).map_err(|_| {
        AppError::bad_request("FIELD_OUT_OF_RANGE")
            .with("field", "questionsPerSection")
            .with("min", 0)
            .with("max", 100)
    })
}

impl ImportTemplateQuery {
    pub fn resolve_counts(&self) -> Result<TypeCounts, AppError> {
        let std_counts = TypeCounts::STANDARD;
        Ok(TypeCounts {
            multiple_choice: bounded_count(self.multiple_choice, std_counts.multiple_choice)?,
            multiple_response: bounded_count(self.multiple_response, std_counts.multiple_response)?,
            true_false: bounded_count(self.true_false, std_counts.true_false)?,
            short_answer: bounded_count(self.short_answer, std_counts.short_answer)?,
            essay: bounded_count(self.essay, std_counts.essay)?,
        })
    }
}

#[derive(Debug, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ImportQuestionsForm {
    #[schema(value_type = String, format = Binary)]
    pub file: Vec<u8>,
    pub package_id: Uuid,
    pub confirm_duplicates: Option<bool>,
}

#[derive(Debug, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ImportPreviewForm {
    #[schema(value_type = String, format = Binary)]
    pub file: Vec<u8>,
    pub package_id: Uuid,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ImportErrorDto {
    pub row: usize,
    pub refusal: Refusal,
}

impl From<ImportRowIssue> for ImportErrorDto {
    fn from(value: ImportRowIssue) -> Self {
        Self {
            row: value.row,
            refusal: value.refusal,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ImportResultDto {
    pub created: usize,
    pub question_ids: Vec<Uuid>,
    pub errors: Vec<ImportErrorDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SheetIdentityDto {
    pub version: Option<i32>,
    pub teacher_name: String,
    pub nik: String,
    pub subject_name: String,
    pub grade_level: Option<i32>,
}

impl From<SheetIdentity> for SheetIdentityDto {
    fn from(value: SheetIdentity) -> Self {
        Self {
            version: value.version,
            teacher_name: value.teacher_name,
            nik: value.nik,
            subject_name: value.subject_name,
            grade_level: value.grade_level,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub struct ImportCountsDto {
    pub multiple_choice: usize,
    pub multiple_response: usize,
    pub true_false: usize,
    pub short_answer: usize,
    pub essay: usize,
}

impl From<TypeCounts> for ImportCountsDto {
    fn from(value: TypeCounts) -> Self {
        Self {
            multiple_choice: value.multiple_choice,
            multiple_response: value.multiple_response,
            true_false: value.true_false,
            short_answer: value.short_answer,
            essay: value.essay,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub struct ImportPointsDto {
    pub multiple_choice: f64,
    pub multiple_response: f64,
    pub true_false: f64,
    pub short_answer: f64,
    pub essay: f64,
}

impl From<TypePoints> for ImportPointsDto {
    fn from(value: TypePoints) -> Self {
        Self {
            multiple_choice: value.multiple_choice,
            multiple_response: value.multiple_response,
            true_false: value.true_false,
            short_answer: value.short_answer,
            essay: value.essay,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ImportPreviewDto {
    pub identity: SheetIdentityDto,
    pub author_name: Option<String>,
    pub counts: ImportCountsDto,
    pub points: ImportPointsDto,
    pub total_points: f64,
    pub total: usize,
    pub errors: Vec<ImportErrorDto>,
    pub warnings: Vec<Refusal>,
    pub duplicate_rows: Vec<usize>,
    pub can_save: bool,
}
