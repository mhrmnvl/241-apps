use chrono::{DateTime, Utc};
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::exam_packages::domain::{
    AdjustedPackageItemKey, ExamPackagePrintView, ExamPackageStatus, PackagePrintItem,
};
use crate::modules::questions::{ItemResolution, QuestionContent, QuestionType};

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ExamPackagePrintItemDto {
    pub question_id: Uuid,
    pub question_version: i32,
    pub position: i32,
    #[serde(rename = "type")]
    pub question_type: QuestionType,
    pub body_html: String,
    pub content: QuestionContent,
    pub points: f64,
    pub resolution: ItemResolution,
}

impl From<PackagePrintItem> for ExamPackagePrintItemDto {
    fn from(item: PackagePrintItem) -> Self {
        Self {
            question_id: item.question_id,
            question_version: item.question_version,
            position: item.position,
            question_type: item.question_type,
            body_html: item.body_html,
            content: item.content,
            points: item.points,
            resolution: item.resolution,
        }
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ExamPackagePrintDto {
    pub id: Uuid,
    pub title: String,
    pub subject_id: Uuid,
    pub grade_id: Uuid,
    pub status: ExamPackageStatus,
    pub locked_at: Option<DateTime<Utc>>,
    pub created_by_id: Uuid,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub items: Vec<ExamPackagePrintItemDto>,
}

impl From<ExamPackagePrintView> for ExamPackagePrintDto {
    fn from(row: ExamPackagePrintView) -> Self {
        Self {
            id: row.package.id,
            title: row.package.title,
            subject_id: row.package.subject_id,
            grade_id: row.package.grade_id,
            status: row.package.status,
            locked_at: row.package.locked_at,
            created_by_id: row.package.created_by_id,
            created_at: row.package.created_at,
            updated_at: row.package.updated_at,
            items: row
                .items
                .into_iter()
                .map(ExamPackagePrintItemDto::from)
                .collect(),
        }
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AdjustedPackageItemKeyDto {
    pub package_id: Uuid,
    pub question_id: Uuid,
    pub resolution: ItemResolution,
    pub rescored_sessions: usize,
}

impl From<AdjustedPackageItemKey> for AdjustedPackageItemKeyDto {
    fn from(row: AdjustedPackageItemKey) -> Self {
        Self {
            package_id: row.package_id,
            question_id: row.question_id,
            resolution: row.resolution,
            rescored_sessions: row.rescored_sessions,
        }
    }
}
