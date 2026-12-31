use jiff::Timestamp;
use service_kit::error::AppError;
use service_kit::pagination::PaginationParams;
use service_kit::response::PaginatedResponse;
use sqlx::PgPool;
use uuid::Uuid;

use super::domain::{
    CreateStoryRequest, PublicStoryListQuery, StoryAdminDto, StoryDto, StoryKind, StoryListQuery,
    UpdateStoryRequest,
};
use super::repo::{self, PublicStoryRow, StoryRow};
use crate::shared::content::kept::{KeptFilter, list_kept};
use crate::shared::content::lifecycle::{self, LifecycleStep};
use crate::shared::content::published::{KindListResponse, list_published};
use crate::shared::content::table::{ContentRow, find_by_id};
use crate::state::PortalState;

pub(super) async fn list_stories(
    state: &PortalState,
    query: StoryListQuery,
) -> Result<PaginatedResponse<StoryAdminDto>, AppError> {
    let filter = KeptFilter {
        kind: query.kind,
        status: query.status,
        include_deleted: query.include_deleted.unwrap_or(false),
    };
    let pages = PaginationParams {
        page: query.page,
        limit: query.limit,
    };
    list_kept::<StoryRow, _, _>(&state.pool, filter, pages).await
}

pub(super) async fn get_story(state: &PortalState, id: Uuid) -> Result<StoryAdminDto, AppError> {
    let row: StoryRow = find_by_id(&state.pool, id).await?;
    if row.publication.is_deleted() {
        return Err(StoryRow::TABLE.not_found());
    }
    Ok(row.into())
}

pub(super) async fn create_story(
    state: &PortalState,
    actor_id: Uuid,
    input: CreateStoryRequest,
) -> Result<StoryAdminDto, AppError> {
    let fields = input.validate()?;
    let mut tx = state.pool.begin().await?;
    let id = repo::insert_story_tx(&mut tx, actor_id, &fields).await?;
    let created: StoryRow = find_by_id(&mut *tx, id).await?;
    tx.commit().await?;
    Ok(created.into())
}

pub(super) async fn update_story(
    state: &PortalState,
    id: Uuid,
    input: UpdateStoryRequest,
) -> Result<StoryAdminDto, AppError> {
    let mut tx = state.pool.begin().await?;
    lifecycle::lock_version_tx(&mut tx, StoryRow::TABLE, id, input.version).await?;
    let current: StoryRow = find_by_id(&mut *tx, id).await?;
    let fields = input.merge_into(current.into()).validate()?;
    repo::update_story_tx(&mut tx, id, &fields).await?;
    let updated: StoryRow = find_by_id(&mut *tx, id).await?;
    tx.commit().await?;
    state.public_cache.invalidate().await;
    Ok(updated.into())
}

pub(super) async fn change_story(
    state: &PortalState,
    id: Uuid,
    step: LifecycleStep,
) -> Result<StoryAdminDto, AppError> {
    let row: StoryRow = lifecycle::take_step(state, id, step).await?;
    Ok(row.into())
}

pub(super) async fn list_public_stories(
    state: &PortalState,
    query: PublicStoryListQuery,
) -> Result<KindListResponse<StoryDto, StoryKind>, AppError> {
    let pages = PaginationParams {
        page: query.page,
        limit: query.limit,
    };
    list_published::<PublicStoryRow, _, _>(state, query.kind, pages).await
}

pub(super) async fn normalize_due_scheduled(
    pool: &PgPool,
    now: Timestamp,
) -> Result<u64, AppError> {
    lifecycle::normalize_due_scheduled(pool, StoryRow::TABLE, now).await
}
