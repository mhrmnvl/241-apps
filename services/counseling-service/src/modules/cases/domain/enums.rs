use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum CaseCategory {
    Personal,
    Social,
    Learning,
    WorshipMoral,
    Discipline,
    Career,
}

impl CaseCategory {
    pub(crate) fn as_db(self) -> &'static str {
        match self {
            Self::Personal => "PERSONAL",
            Self::Social => "SOCIAL",
            Self::Learning => "LEARNING",
            Self::WorshipMoral => "WORSHIP_MORAL",
            Self::Discipline => "DISCIPLINE",
            Self::Career => "CAREER",
        }
    }

    pub(crate) fn from_db(raw: &str) -> Result<Self, AppError> {
        match raw {
            "PERSONAL" => Ok(Self::Personal),
            "SOCIAL" => Ok(Self::Social),
            "LEARNING" => Ok(Self::Learning),
            "WORSHIP_MORAL" => Ok(Self::WorshipMoral),
            "DISCIPLINE" => Ok(Self::Discipline),
            "CAREER" => Ok(Self::Career),
            _ => Err(AppError::internal(format!("invalid case category: {raw}"))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum CaseSource {
    StudentAffairs,
    CounselorInitiative,
    HomeroomReferral,
    ParentRequest,
    StudentRequest,
}

impl CaseSource {
    pub(crate) fn as_db(self) -> &'static str {
        match self {
            Self::StudentAffairs => "STUDENT_AFFAIRS",
            Self::CounselorInitiative => "COUNSELOR_INITIATIVE",
            Self::HomeroomReferral => "HOMEROOM_REFERRAL",
            Self::ParentRequest => "PARENT_REQUEST",
            Self::StudentRequest => "STUDENT_REQUEST",
        }
    }

    pub(crate) fn from_db(raw: &str) -> Result<Self, AppError> {
        match raw {
            "STUDENT_AFFAIRS" => Ok(Self::StudentAffairs),
            "COUNSELOR_INITIATIVE" => Ok(Self::CounselorInitiative),
            "HOMEROOM_REFERRAL" => Ok(Self::HomeroomReferral),
            "PARENT_REQUEST" => Ok(Self::ParentRequest),
            "STUDENT_REQUEST" => Ok(Self::StudentRequest),
            _ => Err(AppError::internal(format!("invalid case source: {raw}"))),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum CaseStatus {
    #[default]
    Open,
    InProgress,
    Monitoring,
    Resolved,
    Closed,
}

impl CaseStatus {
    pub(crate) fn as_db(self) -> &'static str {
        match self {
            Self::Open => "OPEN",
            Self::InProgress => "IN_PROGRESS",
            Self::Monitoring => "MONITORING",
            Self::Resolved => "RESOLVED",
            Self::Closed => "CLOSED",
        }
    }

    pub(crate) fn from_db(raw: &str) -> Result<Self, AppError> {
        match raw {
            "OPEN" => Ok(Self::Open),
            "IN_PROGRESS" => Ok(Self::InProgress),
            "MONITORING" => Ok(Self::Monitoring),
            "RESOLVED" => Ok(Self::Resolved),
            "CLOSED" => Ok(Self::Closed),
            _ => Err(AppError::internal(format!("invalid case status: {raw}"))),
        }
    }

    pub(crate) fn is_closed_state(self) -> bool {
        matches!(self, Self::Resolved | Self::Closed)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum SessionMethod {
    Individual,
    Group,
    Mediation,
    ParentConsultation,
    HomeVisit,
}

impl SessionMethod {
    pub(crate) fn as_db(self) -> &'static str {
        match self {
            Self::Individual => "INDIVIDUAL",
            Self::Group => "GROUP",
            Self::Mediation => "MEDIATION",
            Self::ParentConsultation => "PARENT_CONSULTATION",
            Self::HomeVisit => "HOME_VISIT",
        }
    }

    pub(crate) fn from_db(raw: &str) -> Result<Self, AppError> {
        match raw {
            "INDIVIDUAL" => Ok(Self::Individual),
            "GROUP" => Ok(Self::Group),
            "MEDIATION" => Ok(Self::Mediation),
            "PARENT_CONSULTATION" => Ok(Self::ParentConsultation),
            "HOME_VISIT" => Ok(Self::HomeVisit),
            _ => Err(AppError::internal(format!("invalid session method: {raw}"))),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum CaseSortBy {
    #[default]
    #[serde(alias = "openedOn")]
    OpenedOn,
    #[serde(alias = "status")]
    Status,
    #[serde(alias = "caseNumber")]
    CaseNumber,
    #[serde(alias = "createdAt")]
    CreatedAt,
}

impl CaseSortBy {
    pub(crate) fn as_sql_column(self) -> &'static str {
        match self {
            Self::OpenedOn => "cc.opened_on",
            Self::Status => "cc.status",
            Self::CaseNumber => "cc.case_number",
            Self::CreatedAt => "cc.created_at",
        }
    }
}
