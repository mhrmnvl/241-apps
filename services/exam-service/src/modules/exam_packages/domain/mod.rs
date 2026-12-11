mod entities;
mod lifecycle;

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::error::ExamError;

pub use entities::{
    AdjustedPackageItemKey, ExamPackage, ExamPackageDetail, ExamPackagePrintView,
    ExamPackageSummary, ExamPackageView, PackageEdit, PackageItem, PackageItemView,
    PackagePrintItem, PackageQuestionNote, PackageReview,
};
pub use lifecycle::{
    MAX_PACKAGE_QUESTIONS, MAX_TITLE_LENGTH, PACKAGE_CHANGED_MESSAGE, assert_can_change,
    assert_can_review, assert_can_schedule, assert_can_submit, assert_can_take_from,
    assert_editable, assert_not_own_review, assert_override_matches_type, normalize_title,
    question_marker,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ExamPackageStatus {
    Draft,
    Submitted,
    Returned,
    Approved,
    Locked,
}

impl ExamPackageStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "DRAFT",
            Self::Submitted => "SUBMITTED",
            Self::Returned => "RETURNED",
            Self::Approved => "APPROVED",
            Self::Locked => "LOCKED",
        }
    }

    pub fn parse_db(raw: &str) -> Result<Self, ExamError> {
        match raw {
            "DRAFT" => Ok(Self::Draft),
            "SUBMITTED" => Ok(Self::Submitted),
            "RETURNED" => Ok(Self::Returned),
            "APPROVED" => Ok(Self::Approved),
            "LOCKED" => Ok(Self::Locked),
            other => Err(ExamError::internal(format!(
                "invalid exam package status: {other}"
            ))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum QuestionMarker {
    New,
    Changed,
    Copied,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PackageReviewAction {
    Submit,
    Approve,
    Return,
}

impl PackageReviewAction {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Submit => "SUBMIT",
            Self::Approve => "APPROVE",
            Self::Return => "RETURN",
        }
    }

    pub fn parse_db(raw: &str) -> Result<Self, ExamError> {
        match raw {
            "SUBMIT" => Ok(Self::Submit),
            "APPROVE" => Ok(Self::Approve),
            "RETURN" => Ok(Self::Return),
            other => Err(ExamError::internal(format!(
                "invalid package review action: {other}"
            ))),
        }
    }
}
