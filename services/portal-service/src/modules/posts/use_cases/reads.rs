use jiff::Timestamp;
use platform_core::error::AppError;
use platform_core::pagination::{NormalizedPagination, PaginationParams};
use platform_core::response::PaginatedResponse;
use platform_core::sql::contains_pattern;
use uuid::Uuid;

use super::super::domain::{
    AdminPostListQuery, PostAdminDetailDto, PostAdminSummaryDto, PostDetailDto,
    to_admin_summary_dto,
};
use super::super::repo::queries::{self, AdminPostFilter};
use super::{author_name_for, hydrate_admin_detail, hydrate_public_detail, resolve_author_names};
use crate::state::PortalState;

pub(crate) async fn list_admin_posts(
    state: &PortalState,
    query: AdminPostListQuery,
) -> Result<PaginatedResponse<PostAdminSummaryDto>, AppError> {
    let NormalizedPagination {
        page,
        limit,
        offset,
    } = PaginationParams {
        page: query.page,
        limit: query.limit.or(Some(10)),
    }
    .validated()?;
    let search_pattern = contains_pattern(query.search.as_deref());
    let filter = AdminPostFilter {
        post_type: query.post_type,
        status: query.status,
        category_id: query.category_id,
        search_pattern: search_pattern.as_deref(),
        include_deleted: query.include_deleted.unwrap_or(false),
    };
    let (rows, total) = queries::find_admin_posts(&state.pool, &filter, limit, offset).await?;
    let author_ids: Vec<Uuid> = rows.iter().map(|r| r.author_id).collect();
    let names = resolve_author_names(state.profile_lookup.as_ref(), &author_ids).await;
    let items = rows
        .into_iter()
        .map(|row| {
            let author_name = author_name_for(&names, row.author_id);
            to_admin_summary_dto(row, author_name)
        })
        .collect();
    Ok(PaginatedResponse::new(items, total, page, limit))
}

pub(crate) async fn get_admin_post(
    state: &PortalState,
    id: Uuid,
) -> Result<PostAdminDetailDto, AppError> {
    let row = queries::find_active_post_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("POST_NOT_FOUND"))?;
    hydrate_admin_detail(state, row).await
}

pub(crate) async fn preview_admin_post(
    state: &PortalState,
    id: Uuid,
) -> Result<PostDetailDto, AppError> {
    let row = queries::find_active_post_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("POST_NOT_FOUND"))?;
    hydrate_public_detail(state, row, Timestamp::now()).await
}
