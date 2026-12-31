use jiff::Timestamp;
use service_kit::error::AppError;
use service_kit::pagination::PaginationParams;
use service_kit::response::PaginatedResponse;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::domain::{
    CreateWorkRequest, PublicWorkListQuery, UpdateWorkRequest, WorkAdminDto, WorkDto, WorkFields,
    WorkKind, WorkListQuery,
};
use super::repo::{self, PublicWorkRow, WorkRow};
use crate::modules::files;
use crate::shared::content::kept::{KeptFilter, list_kept};
use crate::shared::content::lifecycle::{self, LifecycleStep};
use crate::shared::content::published::{KindListResponse, list_published};
use crate::shared::content::table::{ContentRow, find_by_id};
use crate::state::PortalState;

pub(super) async fn list_works(
    state: &PortalState,
    query: WorkListQuery,
) -> Result<PaginatedResponse<WorkAdminDto>, AppError> {
    let filter = KeptFilter {
        kind: query.kind,
        status: query.status,
        include_deleted: query.include_deleted.unwrap_or(false),
    };
    let pages = PaginationParams {
        page: query.page,
        limit: query.limit,
    };
    list_kept::<WorkRow, _, _>(&state.pool, filter, pages).await
}

pub(super) async fn get_work(state: &PortalState, id: Uuid) -> Result<WorkAdminDto, AppError> {
    let row: WorkRow = find_by_id(&state.pool, id).await?;
    if row.publication.is_deleted() {
        return Err(WorkRow::TABLE.not_found());
    }
    Ok(row.into())
}

async fn check_image_tx(
    tx: &mut Transaction<'_, Postgres>,
    fields: &WorkFields,
) -> Result<(), AppError> {
    let ids: Vec<Uuid> = fields.image.iter().map(|image| image.file_id).collect();
    files::assert_active_image_files_tx(tx, &ids).await
}

pub(super) async fn create_work(
    state: &PortalState,
    actor_id: Uuid,
    input: CreateWorkRequest,
) -> Result<WorkAdminDto, AppError> {
    let fields = input.validate()?;
    let mut tx = state.pool.begin().await?;
    check_image_tx(&mut tx, &fields).await?;
    let id = repo::insert_work_tx(&mut tx, actor_id, &fields).await?;
    let created: WorkRow = find_by_id(&mut *tx, id).await?;
    tx.commit().await?;
    Ok(created.into())
}

pub(super) async fn update_work(
    state: &PortalState,
    id: Uuid,
    input: UpdateWorkRequest,
) -> Result<WorkAdminDto, AppError> {
    let mut tx = state.pool.begin().await?;
    lifecycle::lock_version_tx(&mut tx, WorkRow::TABLE, id, input.version).await?;
    let current: WorkRow = find_by_id(&mut *tx, id).await?;
    let fields = input.merge_into(current.into()).validate()?;
    check_image_tx(&mut tx, &fields).await?;
    repo::update_work_tx(&mut tx, id, &fields).await?;
    let updated: WorkRow = find_by_id(&mut *tx, id).await?;
    tx.commit().await?;
    state.public_cache.invalidate().await;
    Ok(updated.into())
}

pub(super) async fn change_work(
    state: &PortalState,
    id: Uuid,
    step: LifecycleStep,
) -> Result<WorkAdminDto, AppError> {
    let row: WorkRow = lifecycle::take_step(state, id, step).await?;
    Ok(row.into())
}

pub(super) async fn list_public_works(
    state: &PortalState,
    query: PublicWorkListQuery,
) -> Result<KindListResponse<WorkDto, WorkKind>, AppError> {
    let pages = PaginationParams {
        page: query.page,
        limit: query.limit,
    };
    list_published::<PublicWorkRow, _, _>(state, query.kind, pages).await
}

pub(super) async fn normalize_due_scheduled(
    pool: &PgPool,
    now: Timestamp,
) -> Result<u64, AppError> {
    lifecycle::normalize_due_scheduled(pool, WorkRow::TABLE, now).await
}
