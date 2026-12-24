use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct QueueResponse<T, M> {
    pub status_code: u16,
    pub message: String,
    pub data: Vec<T>,
    pub meta: M,
}

impl<T, M> QueueResponse<T, M> {
    pub fn new(data: Vec<T>, meta: M) -> Self {
        Self {
            status_code: StatusCode::OK.as_u16(),
            message: "Success".to_owned(),
            data,
            meta,
        }
    }
}

impl<T: Serialize, M: Serialize> IntoResponse for QueueResponse<T, M> {
    fn into_response(self) -> Response {
        (StatusCode::OK, Json(self)).into_response()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PageMeta {
    pub page: i64,
    pub limit: i64,
    pub total: i64,
}

impl PageMeta {
    pub const fn new(page: i64, limit: i64, total: i64) -> Self {
        Self { page, limit, total }
    }
}

pub fn normalize_optional_note(raw: Option<&str>) -> Option<String> {
    raw.map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}
