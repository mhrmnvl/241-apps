use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use utoipa::ToSchema;

use crate::shared::http_utils::escape_like;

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
    pub total_pages: i64,
}

impl PageMeta {
    pub const fn new(page: i64, limit: i64, total: i64) -> Self {
        Self {
            page,
            limit,
            total,
            total_pages: compute_total_pages(total, limit),
        }
    }
}

pub const fn compute_total_pages(total: i64, limit: i64) -> i64 {
    if total <= 0 || limit <= 0 {
        0
    } else {
        (total - 1) / limit + 1
    }
}

pub fn search_like_pattern(search: Option<&str>) -> Option<String> {
    search
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{}%", escape_like(s)))
}

pub fn normalize_optional_note(raw: Option<&str>) -> Option<String> {
    raw.map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_total_pages_with_ceiling_and_zero_guard() {
        assert_eq!(compute_total_pages(0, 20), 0);
        assert_eq!(compute_total_pages(1, 20), 1);
        assert_eq!(compute_total_pages(20, 20), 1);
        assert_eq!(compute_total_pages(21, 20), 2);
        assert_eq!(compute_total_pages(10, 0), 0);
    }
}
