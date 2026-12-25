use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use platform_core::gender::UserGender;
use platform_core::patch::PatchField;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::dto::ReportCardDto;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReportCardEnrollmentProfileDto {
    pub name: Option<String>,
    #[schema(value_type = Option<UserGender>)]
    pub gender: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReportCardEnrollmentUserDto {
    pub profile: Option<ReportCardEnrollmentProfileDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReportCardEnrollmentStudentDto {
    pub nis: Option<String>,
    pub nisn: Option<String>,
    pub user: Option<ReportCardEnrollmentUserDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReportCardEnrollmentClassroomDto {
    pub name: Option<String>,
    pub code: Option<String>,
    pub grade_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReportCardNamedRefDto {
    pub name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReportCardEnrollmentSemesterDto {
    #[serde(rename = "type")]
    pub semester_type: Option<ReportCardNamedRefDto>,
    pub academic_year: Option<ReportCardNamedRefDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReportCardEnrollmentDto {
    pub id: Uuid,
    pub classroom_id: Uuid,
    pub semester_id: Uuid,
    pub student: Option<ReportCardEnrollmentStudentDto>,
    pub classroom: Option<ReportCardEnrollmentClassroomDto>,
    pub semester: Option<ReportCardEnrollmentSemesterDto>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReportCardSummaryDto {
    pub published: i64,
    pub draft: i64,
    pub average_score: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReportCardListMeta {
    pub total: i64,
    pub page: i64,
    pub limit: i64,
    pub summary: ReportCardSummaryDto,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReportCardPaginatedResponse {
    pub status_code: u16,
    pub message: String,
    pub data: Vec<ReportCardDto>,
    pub meta: ReportCardListMeta,
}

impl ReportCardPaginatedResponse {
    pub(crate) fn new(
        data: Vec<ReportCardDto>,
        total: i64,
        page: i64,
        limit: i64,
        summary: ReportCardSummaryDto,
    ) -> Self {
        Self {
            status_code: StatusCode::OK.as_u16(),
            message: "Success".to_owned(),
            data,
            meta: ReportCardListMeta {
                total,
                page,
                limit,
                summary,
            },
        }
    }
}

impl IntoResponse for ReportCardPaginatedResponse {
    fn into_response(self) -> Response {
        (StatusCode::OK, Json(self)).into_response()
    }
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EnrollmentIdsRequest {
    pub enrollment_ids: Vec<Uuid>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GenerateReportCardRequest {
    pub enrollment_id: Uuid,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub employee_note: PatchField<String>,
    #[serde(default)]
    pub skip_ranking: Option<bool>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateReportCardRequest {
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub employee_note: PatchField<String>,
}

#[derive(Debug, Clone, Copy, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BulkClassroomReportCardRequest {
    pub classroom_id: Uuid,
    pub semester_id: Uuid,
}
