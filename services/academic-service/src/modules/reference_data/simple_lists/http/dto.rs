use platform_core::error::AppError;
use platform_core::pagination::{NormalizedPagination, PaginationParams};
use serde::Deserialize;
use utoipa::IntoParams;

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SimpleListQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub search: Option<String>,
    pub is_active: Option<bool>,
}

impl SimpleListQuery {
    pub(super) fn normalized_pagination(&self) -> Result<NormalizedPagination, AppError> {
        PaginationParams {
            page: self.page,
            limit: self.limit,
        }
        .validated()
    }
}
