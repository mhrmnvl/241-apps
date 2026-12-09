use platform_core::pagination::SortOrder;
use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::modules::letters::domain::{LetterSortBy, LetterStatus, LetterType};

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListSignersQuery {
    pub is_active: Option<bool>,
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LetterCountersQuery {
    pub year: Option<i32>,
}

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListLettersQuery {
    pub letter_type: Option<LetterType>,
    pub status: Option<LetterStatus>,
    pub student_id: Option<Uuid>,
    pub semester_id: Option<Uuid>,
    pub letter_year: Option<i32>,
    pub activity_id: Option<Uuid>,
    pub search: Option<String>,
    pub sort_by: Option<LetterSortBy>,
    pub sort_order: Option<SortOrder>,
    pub page: Option<i64>,
    pub limit: Option<i64>,
}

#[derive(ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UploadBinaryFileForm {
    #[schema(value_type = String, format = Binary)]
    #[expect(
        dead_code,
        reason = "Used by utoipa OpenAPI multipart schema generation"
    )]
    pub file: Vec<u8>,
}

#[derive(ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UploadLetterAttachmentForm {
    #[schema(value_type = String, format = Binary)]
    #[expect(
        dead_code,
        reason = "Used by utoipa OpenAPI multipart schema generation"
    )]
    pub file: Vec<u8>,
    #[expect(
        dead_code,
        reason = "Used by utoipa OpenAPI multipart schema generation"
    )]
    pub label: Option<String>,
    #[expect(
        dead_code,
        reason = "Used by utoipa OpenAPI multipart schema generation"
    )]
    pub include_in_print: Option<bool>,
    #[expect(
        dead_code,
        reason = "Used by utoipa OpenAPI multipart schema generation"
    )]
    pub sort_order: Option<i32>,
}
