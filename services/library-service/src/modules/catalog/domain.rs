use chrono::{DateTime, NaiveDate, Utc};
use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CopyCondition {
    Good,
    Damaged,
    Lost,
}

impl CopyCondition {
    pub fn as_db(self) -> &'static str {
        match self {
            Self::Good => "GOOD",
            Self::Damaged => "DAMAGED",
            Self::Lost => "LOST",
        }
    }

    pub fn from_db(raw: &str) -> Result<Self, AppError> {
        match raw {
            "GOOD" => Ok(Self::Good),
            "DAMAGED" => Ok(Self::Damaged),
            "LOST" => Ok(Self::Lost),
            _ => Err(AppError::internal(format!("invalid condition: {raw}"))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CopyStatus {
    Available,
    Borrowed,
    Maintenance,
    Retired,
}

impl CopyStatus {
    pub fn as_db(self) -> &'static str {
        match self {
            Self::Available => "AVAILABLE",
            Self::Borrowed => "BORROWED",
            Self::Maintenance => "MAINTENANCE",
            Self::Retired => "RETIRED",
        }
    }

    pub fn from_db(raw: &str) -> Result<Self, AppError> {
        match raw {
            "AVAILABLE" => Ok(Self::Available),
            "BORROWED" => Ok(Self::Borrowed),
            "MAINTENANCE" => Ok(Self::Maintenance),
            "RETIRED" => Ok(Self::Retired),
            _ => Err(AppError::internal(format!("invalid copy status: {raw}"))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AcquisitionSource {
    Bos,
    Grant,
    Purchase,
    Other,
}

impl AcquisitionSource {
    pub fn as_db(self) -> &'static str {
        match self {
            Self::Bos => "BOS",
            Self::Grant => "GRANT",
            Self::Purchase => "PURCHASE",
            Self::Other => "OTHER",
        }
    }

    pub fn from_db(raw: &str) -> Result<Self, AppError> {
        match raw {
            "BOS" => Ok(Self::Bos),
            "GRANT" => Ok(Self::Grant),
            "PURCHASE" => Ok(Self::Purchase),
            "OTHER" => Ok(Self::Other),
            _ => Err(AppError::internal(format!("invalid source: {raw}"))),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TitleSortBy {
    #[default]
    Title,
    Author,
    PublishYear,
    CreatedAt,
}

impl TitleSortBy {
    pub fn as_sql_column(self) -> &'static str {
        match self {
            Self::Title => "t.title",
            Self::Author => "t.author",
            Self::PublishYear => "t.publish_year",
            Self::CreatedAt => "t.created_at",
        }
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct BookCategory {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct BookTitle {
    pub id: Uuid,
    pub category_id: Uuid,
    pub category_name: String,
    pub title: String,
    pub author: String,
    pub publisher: Option<String>,
    pub publish_year: Option<i16>,
    pub isbn: Option<String>,
    pub ddc_code: Option<String>,
    pub shelf_location: Option<String>,
    pub language: String,
    pub description: Option<String>,
    pub total_copies: i64,
    pub available_copies: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct BookCopy {
    pub id: Uuid,
    pub title_id: Uuid,
    pub copy_code: String,
    pub condition: CopyCondition,
    pub status: CopyStatus,
    pub acquisition_source: AcquisitionSource,
    pub acquired_at: Option<NaiveDate>,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub fn require_non_empty(raw: &str, label: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request(format!("{label} wajib diisi")));
    }
    Ok(trimmed.to_owned())
}

pub fn normalize_optional(raw: Option<String>) -> Option<String> {
    raw.map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}
