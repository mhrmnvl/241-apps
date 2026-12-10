use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::exam_packages::domain::{
    ExamPackageStatus, PackageReviewAction, QuestionMarker,
};
use crate::modules::questions::{ItemResolution, QuestionContent, QuestionType};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PackageEdit {
    pub expected: ExamPackageStatus,
    pub next: ExamPackageStatus,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PackageItem {
    pub id: Uuid,
    pub question_id: Uuid,
    pub question_version: i32,
    pub position: i32,
    pub resolution: ItemResolution,
    pub override_content: Option<Value>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExamPackage {
    pub id: Uuid,
    pub title: String,
    pub subject_id: Uuid,
    pub grade_id: Uuid,
    pub status: ExamPackageStatus,
    pub locked_at: Option<DateTime<Utc>>,
    pub created_by_id: Uuid,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ExamPackageDetail {
    pub package: ExamPackage,
    pub items: Vec<PackageItem>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExamPackageSummary {
    pub package: ExamPackage,
    pub item_count: i64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PackageItemView {
    pub question_id: Uuid,
    pub question_version: i32,
    pub position: i32,
    pub question_type: QuestionType,
    pub marker: QuestionMarker,
    pub summary: String,
    pub points: f64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PackageQuestionNote {
    pub question_id: Uuid,
    pub note: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackageReview {
    pub id: Uuid,
    pub package_id: Uuid,
    pub action: PackageReviewAction,
    pub by_user_id: Uuid,
    pub note: Option<String>,
    pub question_notes: Vec<PackageQuestionNote>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ExamPackageView {
    pub package: ExamPackage,
    pub items: Vec<PackageItemView>,
    pub reviews: Vec<PackageReview>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PackagePrintItem {
    pub question_id: Uuid,
    pub question_version: i32,
    pub position: i32,
    pub question_type: QuestionType,
    pub body_html: String,
    pub content: QuestionContent,
    pub points: f64,
    pub resolution: ItemResolution,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ExamPackagePrintView {
    pub package: ExamPackage,
    pub items: Vec<PackagePrintItem>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdjustedPackageItemKey {
    pub package_id: Uuid,
    pub question_id: Uuid,
    pub resolution: ItemResolution,
    pub rescored_sessions: usize,
}
