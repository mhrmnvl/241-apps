use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum IncomingLetterUrgency {
    #[default]
    Normal,
    Important,
    Urgent,
}

impl IncomingLetterUrgency {
    pub const fn as_db(self) -> &'static str {
        match self {
            Self::Normal => "NORMAL",
            Self::Important => "IMPORTANT",
            Self::Urgent => "URGENT",
        }
    }

    pub fn from_db(raw: &str) -> Result<Self, AppError> {
        match raw {
            "NORMAL" => Ok(Self::Normal),
            "IMPORTANT" => Ok(Self::Important),
            "URGENT" => Ok(Self::Urgent),
            other => Err(AppError::internal(format!(
                "unknown incoming letter urgency in the database: {other}"
            ))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DispositionStatus {
    Pending,
    InProgress,
    Completed,
}

impl DispositionStatus {
    pub const fn as_db(self) -> &'static str {
        match self {
            Self::Pending => "PENDING",
            Self::InProgress => "IN_PROGRESS",
            Self::Completed => "COMPLETED",
        }
    }

    pub fn from_db(raw: &str) -> Result<Self, AppError> {
        match raw {
            "PENDING" => Ok(Self::Pending),
            "IN_PROGRESS" => Ok(Self::InProgress),
            "COMPLETED" => Ok(Self::Completed),
            other => Err(AppError::internal(format!(
                "unknown disposition status in the database: {other}"
            ))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum IncomingDispositionStatus {
    None,
    Pending,
    InProgress,
    Completed,
}

impl IncomingDispositionStatus {
    pub fn of(statuses: impl Iterator<Item = DispositionStatus>) -> Self {
        statuses.fold(Self::None, |found, status| match (found, status) {
            (Self::InProgress, _) | (_, DispositionStatus::InProgress) => Self::InProgress,
            (Self::Pending, _) | (_, DispositionStatus::Pending) => Self::Pending,
            _ => Self::Completed,
        })
    }

    pub const fn as_db(self) -> &'static str {
        match self {
            Self::None => "NONE",
            Self::Pending => "PENDING",
            Self::InProgress => "IN_PROGRESS",
            Self::Completed => "COMPLETED",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub enum IncomingLetterSortBy {
    #[default]
    ReceivedDate,
    LetterDate,
    AgendaNumber,
    CreatedAt,
}

impl IncomingLetterSortBy {
    pub const fn as_sql(self) -> &'static str {
        match self {
            Self::ReceivedDate => "received_date",
            Self::LetterDate => "letter_date",
            Self::AgendaNumber => "agenda_number",
            Self::CreatedAt => "created_at",
        }
    }
}
