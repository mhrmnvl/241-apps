use jiff::Timestamp;
use platform_core::actor_names;
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::exam_packages::domain::{
    ExamPackageDetail, ExamPackageStatus, ExamPackageSummary, ExamPackageView, PackageItem,
    PackageItemView, PackageQuestionNote, PackageReview, PackageReviewAction, QuestionMarker,
};
use crate::modules::questions::QuestionType;

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ExamPackageItemDto {
    pub question_id: Uuid,
    pub question_version: i32,
    pub position: i32,
}

actor_names!(PackageReviewDto { actor_id => actor_name });
actor_names!(ExamPackageViewDto { created_by_id => created_by_name; reviews });

impl From<PackageItem> for ExamPackageItemDto {
    fn from(item: PackageItem) -> Self {
        Self {
            question_id: item.question_id,
            question_version: item.question_version,
            position: item.position,
        }
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ExamPackageItemViewDto {
    pub question_id: Uuid,
    pub question_version: i32,
    pub position: i32,
    #[serde(rename = "type")]
    pub question_type: QuestionType,
    pub marker: QuestionMarker,
    pub summary: String,
    pub points: f64,
}

impl From<PackageItemView> for ExamPackageItemViewDto {
    fn from(item: PackageItemView) -> Self {
        Self {
            question_id: item.question_id,
            question_version: item.question_version,
            position: item.position,
            question_type: item.question_type,
            marker: item.marker,
            summary: item.summary,
            points: item.points,
        }
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ExamPackageSummaryDto {
    pub id: Uuid,
    pub title: String,
    pub subject_id: Uuid,
    pub grade_id: Uuid,
    pub status: ExamPackageStatus,
    pub locked_at: Option<Timestamp>,
    pub created_by_id: Uuid,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub item_count: i64,
}

impl From<ExamPackageSummary> for ExamPackageSummaryDto {
    fn from(row: ExamPackageSummary) -> Self {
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
            item_count: row.item_count,
        }
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ExamPackageDetailDto {
    pub id: Uuid,
    pub title: String,
    pub subject_id: Uuid,
    pub grade_id: Uuid,
    pub status: ExamPackageStatus,
    pub locked_at: Option<Timestamp>,
    pub created_by_id: Uuid,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub items: Vec<ExamPackageItemDto>,
}

impl From<ExamPackageDetail> for ExamPackageDetailDto {
    fn from(row: ExamPackageDetail) -> Self {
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
                .map(ExamPackageItemDto::from)
                .collect(),
        }
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PackageQuestionNoteResponseDto {
    pub question_id: Uuid,
    pub note: String,
}

impl From<PackageQuestionNote> for PackageQuestionNoteResponseDto {
    fn from(row: PackageQuestionNote) -> Self {
        Self {
            question_id: row.question_id,
            note: row.note,
        }
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PackageReviewDto {
    pub id: Uuid,
    pub action: PackageReviewAction,
    pub actor_id: Uuid,
    pub actor_name: Option<String>,
    pub note: Option<String>,
    pub question_notes: Vec<PackageQuestionNoteResponseDto>,
    pub created_at: Timestamp,
}

impl From<PackageReview> for PackageReviewDto {
    fn from(row: PackageReview) -> Self {
        Self {
            id: row.id,
            action: row.action,
            actor_id: row.actor_id,
            actor_name: None,
            note: row.note,
            question_notes: row
                .question_notes
                .into_iter()
                .map(PackageQuestionNoteResponseDto::from)
                .collect(),
            created_at: row.created_at,
        }
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ExamPackageViewDto {
    pub id: Uuid,
    pub title: String,
    pub subject_id: Uuid,
    pub grade_id: Uuid,
    pub status: ExamPackageStatus,
    pub locked_at: Option<Timestamp>,
    pub created_by_id: Uuid,
    pub created_by_name: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub items: Vec<ExamPackageItemViewDto>,
    pub reviews: Vec<PackageReviewDto>,
}

impl From<ExamPackageView> for ExamPackageViewDto {
    fn from(row: ExamPackageView) -> Self {
        Self {
            id: row.package.id,
            title: row.package.title,
            subject_id: row.package.subject_id,
            grade_id: row.package.grade_id,
            status: row.package.status,
            locked_at: row.package.locked_at,
            created_by_id: row.package.created_by_id,
            created_by_name: None,
            created_at: row.package.created_at,
            updated_at: row.package.updated_at,
            items: row.items.into_iter().map(Into::into).collect(),
            reviews: row.reviews.into_iter().map(Into::into).collect(),
        }
    }
}
