use jiff::Timestamp;
use service_kit::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use super::super::domain::{
    AgendaAdminDto, AgendaVersionInput, PublishAgendaInput, to_admin_dto, validate_version,
};
use super::super::repo::lifecycle_commands;
use super::admin::{lock_and_check_version_tx, version_conflict};
use crate::shared::content::schedule::validate_schedule_time;
use crate::state::PortalState;

pub(crate) async fn publish_agenda(
    state: &PortalState,
    id: Uuid,
    input: PublishAgendaInput,
) -> Result<AgendaAdminDto, AppError> {
    let version = validate_version(input.version)?;
    let now = Timestamp::now();
    let schedule = validate_schedule_time(input.scheduled_at, now)?;
    let mut tx = state.pool.begin().await?;
    let _existing = lock_and_check_version_tx(&mut tx, id, version).await?;
    let updated = lifecycle_commands::publish_agenda_tx(
        &mut tx,
        id,
        version,
        schedule.status,
        schedule.published_at,
        schedule.scheduled_at,
        now,
    )
    .await?
    .ok_or_else(version_conflict)?;
    tx.commit().await?;
    state.public_cache.invalidate().await;
    Ok(to_admin_dto(updated))
}

pub(crate) async fn unpublish_agenda(
    state: &PortalState,
    id: Uuid,
    input: AgendaVersionInput,
) -> Result<AgendaAdminDto, AppError> {
    let version = validate_version(input.version)?;
    let mut tx = state.pool.begin().await?;
    let _existing = lock_and_check_version_tx(&mut tx, id, version).await?;
    let updated = lifecycle_commands::unpublish_agenda_tx(&mut tx, id, version, Timestamp::now())
        .await?
        .ok_or_else(version_conflict)?;
    tx.commit().await?;
    state.public_cache.invalidate().await;
    Ok(to_admin_dto(updated))
}

pub(crate) async fn archive_agenda(
    state: &PortalState,
    id: Uuid,
    input: AgendaVersionInput,
) -> Result<AgendaAdminDto, AppError> {
    let version = validate_version(input.version)?;
    let mut tx = state.pool.begin().await?;
    let _existing = lock_and_check_version_tx(&mut tx, id, version).await?;
    let updated = lifecycle_commands::archive_agenda_tx(&mut tx, id, version, Timestamp::now())
        .await?
        .ok_or_else(version_conflict)?;
    tx.commit().await?;
    state.public_cache.invalidate().await;
    Ok(to_admin_dto(updated))
}

pub(crate) async fn delete_agenda(state: &PortalState, id: Uuid) -> Result<(), AppError> {
    let mut tx = state.pool.begin().await?;
    if !lifecycle_commands::soft_delete_agenda_tx(&mut tx, id, Timestamp::now()).await? {
        return Err(AppError::not_found("AGENDA_NOT_FOUND"));
    }
    tx.commit().await?;
    state.public_cache.invalidate().await;
    Ok(())
}

pub(crate) async fn restore_agenda(
    state: &PortalState,
    id: Uuid,
) -> Result<AgendaAdminDto, AppError> {
    let mut tx = state.pool.begin().await?;
    let deleted_at = lifecycle_commands::lock_agenda_deleted_state_tx(&mut tx, id)
        .await?
        .ok_or_else(|| AppError::not_found("AGENDA_NOT_FOUND"))?;
    if deleted_at.is_none() {
        return Err(AppError::bad_request("AGENDA_NOT_DELETED"));
    }
    let restored = lifecycle_commands::restore_agenda_tx(&mut tx, id, Timestamp::now()).await?;
    tx.commit().await?;
    state.public_cache.invalidate().await;
    Ok(to_admin_dto(restored))
}

pub(crate) async fn normalize_due_scheduled(
    pool: &PgPool,
    now: Timestamp,
) -> Result<u64, AppError> {
    lifecycle_commands::normalize_due_scheduled(pool, now).await
}
