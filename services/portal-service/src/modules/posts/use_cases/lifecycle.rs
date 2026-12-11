use jiff::Timestamp;
use platform_core::audit_log::safe_write_audit;
use platform_core::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use super::super::domain::{
    PinPostInput, PostAdminDetailDto, PostRecord, PublishPostInput, VersionInput,
    validate_publish_completeness, validate_schedule_time, validate_version,
};
use super::super::repo::{commands, lifecycle_commands};
use super::{hydrate_admin_detail, post_audit_entry};
use crate::shared::error::PortalHttpError;
use crate::state::PortalState;

async fn lock_and_check_version(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    expected_version: i32,
) -> Result<PostRecord, AppError> {
    let existing = commands::lock_active_post_tx(tx, id)
        .await?
        .ok_or_else(|| AppError::not_found("Konten tidak ditemukan"))?;
    if existing.version != expected_version {
        return Err(AppError::conflict(
            "CONFLICT_VERSION",
            "Versi konten sudah berubah, silakan muat ulang",
        ));
    }
    Ok(existing)
}

async fn reload_post_after_mutation(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    updated_ok: bool,
) -> Result<PostRecord, AppError> {
    if !updated_ok {
        return Err(AppError::conflict(
            "CONFLICT_VERSION",
            "Versi konten sudah berubah, silakan muat ulang",
        ));
    }
    commands::find_post_by_id_tx(tx, id)
        .await?
        .ok_or_else(|| AppError::internal("Gagal memuat konten setelah pembaruan status"))
}

pub(crate) async fn publish_post(
    state: &PortalState,
    actor_id: Uuid,
    id: Uuid,
    input: PublishPostInput,
) -> Result<PostAdminDetailDto, PortalHttpError> {
    let version = validate_version(input.version)?;
    let now = Timestamp::now();
    let mut tx = state.pool.begin().await?;
    let existing = lock_and_check_version(&mut tx, id, version).await?;
    validate_publish_completeness(&existing)?;
    let schedule = validate_schedule_time(input.scheduled_at, now)?;
    let updated_ok = lifecycle_commands::update_post_publish_tx(
        &mut tx,
        id,
        version,
        schedule.status,
        schedule.published_at,
        schedule.scheduled_at,
        now,
    )
    .await?;
    let updated = reload_post_after_mutation(&mut tx, id, updated_ok).await?;
    tx.commit().await?;

    safe_write_audit(
        state.audit_log.as_ref(),
        post_audit_entry(
            actor_id,
            "portal-post.publish",
            updated.id,
            updated.post_type,
            &updated.title,
            &updated.slug,
        ),
    )
    .await;
    state.public_cache.invalidate().await;
    Ok(hydrate_admin_detail(state, updated).await?)
}

pub(crate) async fn unpublish_post(
    state: &PortalState,
    actor_id: Uuid,
    id: Uuid,
    input: VersionInput,
) -> Result<PostAdminDetailDto, AppError> {
    let version = validate_version(input.version)?;
    let now = Timestamp::now();
    let mut tx = state.pool.begin().await?;
    let _existing = lock_and_check_version(&mut tx, id, version).await?;
    let updated_ok =
        lifecycle_commands::update_post_unpublish_tx(&mut tx, id, version, now).await?;
    let updated = reload_post_after_mutation(&mut tx, id, updated_ok).await?;
    tx.commit().await?;

    safe_write_audit(
        state.audit_log.as_ref(),
        post_audit_entry(
            actor_id,
            "portal-post.unpublish",
            updated.id,
            updated.post_type,
            &updated.title,
            &updated.slug,
        ),
    )
    .await;
    state.public_cache.invalidate().await;
    hydrate_admin_detail(state, updated).await
}

pub(crate) async fn archive_post(
    state: &PortalState,
    id: Uuid,
    input: VersionInput,
) -> Result<PostAdminDetailDto, AppError> {
    let version = validate_version(input.version)?;
    let now = Timestamp::now();
    let mut tx = state.pool.begin().await?;
    let _existing = lock_and_check_version(&mut tx, id, version).await?;
    let updated_ok = lifecycle_commands::update_post_archive_tx(&mut tx, id, version, now).await?;
    let updated = reload_post_after_mutation(&mut tx, id, updated_ok).await?;
    tx.commit().await?;

    state.public_cache.invalidate().await;
    hydrate_admin_detail(state, updated).await
}

pub(crate) async fn pin_post(
    state: &PortalState,
    id: Uuid,
    input: PinPostInput,
) -> Result<PostAdminDetailDto, AppError> {
    let version = validate_version(input.version)?;
    let now = Timestamp::now();
    let pinned_at = input.pinned.then_some(now);
    let mut tx = state.pool.begin().await?;
    let _existing = lock_and_check_version(&mut tx, id, version).await?;
    let updated_ok =
        lifecycle_commands::update_post_pin_tx(&mut tx, id, version, pinned_at, now).await?;
    let updated = reload_post_after_mutation(&mut tx, id, updated_ok).await?;
    tx.commit().await?;

    state.public_cache.invalidate().await;
    hydrate_admin_detail(state, updated).await
}
