use chrono::{DateTime, Utc};
use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

pub const MIN_SEQUENCE_YEAR: i32 = 2000;
pub const MAX_SEQUENCE_YEAR: i32 = 2100;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum LetterLayoutType {
    #[default]
    FormalLetter,
    Decree,
}

impl LetterLayoutType {
    pub const fn as_db(self) -> &'static str {
        match self {
            Self::FormalLetter => "FORMAL_LETTER",
            Self::Decree => "DECREE",
        }
    }

    pub fn from_db(raw: &str) -> Result<Self, AppError> {
        match raw {
            "FORMAL_LETTER" => Ok(Self::FormalLetter),
            "DECREE" => Ok(Self::Decree),
            other => Err(AppError::internal(format!(
                "Nilai layout_type tidak dikenal di database: {other}"
            ))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TemplateEntitySource {
    #[default]
    None,
    Student,
    Employee,
    EmployeesMulti,
}

impl TemplateEntitySource {
    pub const fn as_db(self) -> &'static str {
        match self {
            Self::None => "NONE",
            Self::Student => "STUDENT",
            Self::Employee => "EMPLOYEE",
            Self::EmployeesMulti => "EMPLOYEES_MULTI",
        }
    }

    pub fn from_db(raw: &str) -> Result<Self, AppError> {
        match raw {
            "NONE" => Ok(Self::None),
            "STUDENT" => Ok(Self::Student),
            "EMPLOYEE" => Ok(Self::Employee),
            "EMPLOYEES_MULTI" => Ok(Self::EmployeesMulti),
            other => Err(AppError::internal(format!(
                "Nilai entity_source tidak dikenal di database: {other}"
            ))),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct LetterCategory {
    pub id: Uuid,
    pub name: String,
    pub code: String,
    pub default_layout: LetterLayoutType,
    pub number_pattern: Option<String>,
    pub sequence_padding: i32,
    pub description: Option<String>,
    pub is_active: bool,
    pub sort_order: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct LetterCategoryWithSequence {
    pub id: Uuid,
    pub name: String,
    pub code: String,
    pub default_layout: LetterLayoutType,
    pub number_pattern: Option<String>,
    pub sequence_padding: i32,
    pub description: Option<String>,
    pub is_active: bool,
    pub sort_order: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub sequence_year: i32,
    pub last_number: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CategorySequenceResponse {
    pub category_id: Uuid,
    pub year: i32,
    pub last_number: i32,
}

pub fn validate_year(year: i32) -> Result<i32, AppError> {
    if !(MIN_SEQUENCE_YEAR..=MAX_SEQUENCE_YEAR).contains(&year) {
        return Err(AppError::bad_request(format!(
            "Tahun harus antara {MIN_SEQUENCE_YEAR} hingga {MAX_SEQUENCE_YEAR}"
        )));
    }
    Ok(year)
}
