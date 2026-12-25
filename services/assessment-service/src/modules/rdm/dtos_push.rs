use std::fmt;

use jiff::Timestamp;
use platform_core::error::{AppError, Refusal};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::gateway::RdmStep;

#[derive(Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SaveRdmAccountRequest {
    pub username: String,
    pub password: String,
}

impl fmt::Debug for SaveRdmAccountRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SaveRdmAccountRequest")
            .field("username", &self.username)
            .field("password", &"[REDACTED]")
            .finish()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RdmAccountResponseDto {
    pub configured: bool,
    pub username: Option<String>,
    pub verified_at: Option<Timestamp>,
}

#[derive(Debug, Clone, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
#[into_params(parameter_in = Query)]
pub struct RdmPushStatusQuery {
    #[serde(rename = "semesterId")]
    #[param(rename = "semesterId")]
    pub semester_id: Uuid,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PushRdmAllRequest {
    pub semester_id: Uuid,
    pub confirm_resend: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RdmPushBatchResponseDto {
    pub batch_id: Uuid,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PushRdmRequest {
    #[serde(default)]
    pub confirm_resend: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RdmPushStatus {
    Success,
    Failed,
    Skipped,
}

impl RdmPushStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Success => "SUCCESS",
            Self::Failed => "FAILED",
            Self::Skipped => "SKIPPED",
        }
    }

    pub fn from_db(raw: &str) -> Result<Self, AppError> {
        match raw {
            "SUCCESS" => Ok(Self::Success),
            "FAILED" => Ok(Self::Failed),
            "SKIPPED" => Ok(Self::Skipped),
            other => Err(AppError::internal(format!(
                "unknown rdm_push status: {other}"
            ))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum RdmPushStep {
    Login,
    Classes,
    Template,
    Import,
    Rows,
    Send,
    Cancel,
    Weights,
    Snapshot,
    Match,
    Compare,
}

impl RdmPushStep {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Login => "login",
            Self::Classes => "classes",
            Self::Template => "template",
            Self::Import => "import",
            Self::Rows => "rows",
            Self::Send => "send",
            Self::Cancel => "cancel",
            Self::Weights => "weights",
            Self::Snapshot => "snapshot",
            Self::Match => "match",
            Self::Compare => "compare",
        }
    }

    pub fn from_db(raw: &str) -> Result<Self, AppError> {
        match raw {
            "login" => Ok(Self::Login),
            "classes" => Ok(Self::Classes),
            "template" => Ok(Self::Template),
            "import" => Ok(Self::Import),
            "rows" => Ok(Self::Rows),
            "send" => Ok(Self::Send),
            "cancel" => Ok(Self::Cancel),
            "weights" => Ok(Self::Weights),
            "snapshot" => Ok(Self::Snapshot),
            "match" => Ok(Self::Match),
            "compare" => Ok(Self::Compare),
            other => Err(AppError::internal(format!(
                "unknown rdm_push step: {other}"
            ))),
        }
    }
}

impl From<RdmStep> for RdmPushStep {
    fn from(value: RdmStep) -> Self {
        match value {
            RdmStep::Login => Self::Login,
            RdmStep::Classes => Self::Classes,
            RdmStep::Template => Self::Template,
            RdmStep::Import => Self::Import,
            RdmStep::Rows => Self::Rows,
            RdmStep::Send => Self::Send,
            RdmStep::Cancel => Self::Cancel,
            RdmStep::Weights => Self::Weights,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RdmPushDifferenceDto {
    pub student_name: String,
    pub app: Option<i32>,
    pub rdm: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RdmPushResponseDto {
    pub status: RdmPushStatus,
    pub step: Option<RdmPushStep>,
    pub refusal: Option<Refusal>,
    pub written: usize,
    pub unsent_changes: bool,
    pub differences: Vec<RdmPushDifferenceDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RdmLastPushDto {
    pub status: RdmPushStatus,
    pub step: Option<RdmPushStep>,
    pub refusal: Option<Refusal>,
    pub batch_id: Option<Uuid>,
    pub created_at: Timestamp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RdmRowStatus {
    NotReady,
    Ready,
    Success,
    Failed,
    Skipped,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RdmPushStatusRowDto {
    pub teaching_assignment_id: Uuid,
    pub class_name: String,
    pub subject_name: String,
    pub teacher_name: Option<String>,
    pub account_verified: bool,
    pub has_snapshot: bool,
    pub status: RdmRowStatus,
    pub last_push: Option<RdmLastPushDto>,
}
