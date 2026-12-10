use platform_core::pagination::NormalizedPagination;
use serde::Deserialize;
use utoipa::IntoParams;

pub const DEFAULT_LOCAL_PAGE_LIMIT: i64 = 10;
pub const MAX_LOCAL_PAGE_LIMIT: i64 = 1000;

#[derive(Debug, Clone, Copy, Default, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub struct LocalPaginationParams {
    pub page: Option<i64>,
    pub limit: Option<i64>,
}

impl LocalPaginationParams {
    pub fn normalize(self) -> NormalizedPagination {
        self.normalize_default(DEFAULT_LOCAL_PAGE_LIMIT)
    }

    pub fn normalize_default(self, default_limit: i64) -> NormalizedPagination {
        let page = self.page.unwrap_or(1).max(1);
        let limit = self
            .limit
            .unwrap_or(default_limit)
            .clamp(1, MAX_LOCAL_PAGE_LIMIT);
        let offset = (page - 1).saturating_mul(limit);
        NormalizedPagination {
            page,
            limit,
            offset,
        }
    }
}
