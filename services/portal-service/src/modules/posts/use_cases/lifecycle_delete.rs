use jiff::Timestamp;
use platform_core::audit_log::safe_write_audit;
use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use super::super::domain::{PostAdminDetailDto, validate_restore_window};
use super::super::repo::{commands, lifecycle_commands, parse_post_type};
use super::{hydrate_admin_detail, post_audit_entry};
use crate::state::PortalState;

pub(crate) async fn delete_post(
    state: &PortalState,
    actor_id: Uuid,
    id: Uuid,
) -> Result<(), AppError> {
    let mut tx = state.pool.begin().await?;
    let deleted = lifecycle_commands::soft_delete_post_tx(&mut tx, id, Timestamp::now())
        .await?
        .ok_or_else(|| AppError::not_found("Konten tidak ditemukan"))?;
    tx.commit().await?;

    let post_type = parse_post_type(&deleted.0)?;
    safe_write_audit(
        state.audit_log.as_ref(),
        post_audit_entry(
            actor_id,
            "portal-post.delete",
            id,
            post_type,
            &deleted.1,
            &deleted.2,
        ),
    )
    .await;
    state.public_cache.invalidate().await;
    Ok(())
}

pub(crate) async fn restore_post(
    state: &PortalState,
    id: Uuid,
) -> Result<PostAdminDetailDto, AppError> {
    let now = Timestamp::now();
    let mut tx = state.pool.begin().await?;
    let deleted_at = lifecycle_commands::lock_post_deleted_state_tx(&mut tx, id)
        .await?
        .ok_or_else(|| AppError::not_found("Konten tidak ditemukan"))?;
    validate_restore_window(deleted_at, now)?;
    lifecycle_commands::restore_post_tx(&mut tx, id, now).await?;
    let restored = commands::find_post_by_id_tx(&mut tx, id)
        .await?
        .ok_or_else(|| AppError::internal("Gagal memuat konten setelah pemulihan"))?;
    tx.commit().await?;

    state.public_cache.invalidate().await;
    hydrate_admin_detail(state, restored).await
}

pub(crate) async fn normalize_due_scheduled(
    pool: &PgPool,
    now: Timestamp,
) -> Result<u64, AppError> {
    lifecycle_commands::normalize_due_scheduled(pool, now).await
}
