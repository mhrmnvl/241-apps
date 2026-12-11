use jiff::Timestamp;
use platform_core::error::AppError;
use platform_core::patch::PatchField;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use super::super::domain::{
    PostAdminDetailDto, PostRecord, UpdatePostInput, ValidatedPostUpdate, merge_update_fields,
    validate_type_specific_update,
};
use super::super::repo::{commands, slugs};
use super::hydrate_admin_detail;
use crate::modules::files;
use crate::modules::media::{self, MediaOwnerColumn, SyncMediaUsageCommand};
use crate::modules::taxonomy;
use crate::shared::visibility::{ContentStatus, extract_media_ids};
use crate::state::PortalState;

fn collect_patch_file_ids(cmd: &ValidatedPostUpdate) -> Vec<Uuid> {
    let mut ids = Vec::new();
    if let PatchField::Set(cover_id) = cmd.cover_file_id {
        ids.push(cover_id);
    }
    if let PatchField::Set(attachment_id) = cmd.attachment_file_id {
        ids.push(attachment_id);
    }
    ids
}

async fn handle_slug_change_tx(
    tx: &mut Transaction<'_, Postgres>,
    existing: &PostRecord,
    requested_slug: Option<&str>,
) -> Result<String, AppError> {
    let Some(next_slug) = requested_slug else {
        return Ok(existing.slug.clone());
    };
    if next_slug == existing.slug {
        return Ok(existing.slug.clone());
    }
    slugs::acquire_post_slug_lock_tx(tx, existing.post_type, next_slug).await?;
    slugs::assert_explicit_slug_available_tx(tx, existing.post_type, next_slug, existing.id)
        .await?;
    slugs::delete_slug_history_entry_tx(tx, existing.post_type, next_slug).await?;
    if existing.published_at.is_some() {
        slugs::upsert_slug_history_tx(tx, existing.id, existing.post_type, &existing.slug).await?;
    }
    Ok(next_slug.to_owned())
}

async fn lock_and_validate_update_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    cmd: &ValidatedPostUpdate,
) -> Result<PostRecord, AppError> {
    let existing = commands::lock_active_post_tx(tx, id)
        .await?
        .ok_or_else(|| AppError::not_found("Konten tidak ditemukan"))?;
    if existing.version != cmd.version {
        return Err(AppError::conflict(
            "CONFLICT_VERSION",
            "Versi konten sudah berubah, silakan muat ulang",
        ));
    }
    validate_type_specific_update(existing.post_type, &cmd.expires_at, &cmd.attachment_file_id)?;
    if let PatchField::Set(cid) = cmd.category_id
        && !commands::category_is_active_tx(tx, cid).await?
    {
        return Err(AppError::bad_request_code(
            "INVALID_CATEGORY",
            "Kategori konten tidak ditemukan atau sudah dihapus",
        ));
    }
    Ok(existing)
}

async fn sync_post_relations_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    tags: Option<&[String]>,
    body: String,
    cover_file_id: Option<Uuid>,
    attachment_file_id: Option<Uuid>,
) -> Result<PostRecord, AppError> {
    if let Some(tag_names) = tags {
        let resolved = taxonomy::resolve_or_create_tags_tx(tx, tag_names).await?;
        let tag_ids: Vec<Uuid> = resolved.iter().map(|t| t.id).collect();
        taxonomy::set_post_tags_tx(tx, id, &tag_ids).await?;
    }
    media::replace_usages_tx(
        tx,
        SyncMediaUsageCommand {
            column: MediaOwnerColumn::PostId,
            owner_id: id,
            body: Some(body),
            cover_file_id,
            attachment_file_id,
            album_photo_file_ids: Vec::new(),
            profile_file_ids: Vec::new(),
        },
    )
    .await?;
    commands::find_post_by_id_tx(tx, id)
        .await?
        .ok_or_else(|| AppError::internal("Gagal memuat konten yang diperbarui"))
}

async fn persist_post_update(
    state: &PortalState,
    id: Uuid,
    cmd: ValidatedPostUpdate,
) -> Result<PostRecord, AppError> {
    let mut tx = state.pool.begin().await?;
    let existing = lock_and_validate_update_tx(&mut tx, id, &cmd).await?;
    let next_slug = handle_slug_change_tx(&mut tx, &existing, cmd.slug.as_deref()).await?;
    let required_files = collect_patch_file_ids(&cmd);
    let merged = merge_update_fields(existing, next_slug, cmd);
    let body_media_ids = extract_media_ids(&merged.body);
    files::assert_active_files_tx(&mut tx, &required_files, &body_media_ids).await?;
    let updated_row = commands::update_post_fields_tx(
        &mut tx,
        commands::UpdatePostParams {
            id,
            expected_version: merged.expected_version,
            title: &merged.title,
            slug: &merged.slug,
            summary: &merged.summary,
            body: &merged.body,
            cover_file_id: merged.cover_file_id,
            cover_alt_text: merged.cover_alt_text.as_deref(),
            category_id: merged.category_id,
            expires_at: merged.expires_at,
            attachment_file_id: merged.attachment_file_id,
            meta_title: merged.meta_title.as_deref(),
            meta_description: merged.meta_description.as_deref(),
            now: Timestamp::now(),
        },
    )
    .await?;
    if !updated_row {
        return Err(AppError::conflict(
            "CONFLICT_VERSION",
            "Versi konten sudah berubah, silakan muat ulang",
        ));
    }
    let reloaded = sync_post_relations_tx(
        &mut tx,
        id,
        merged.tags.as_deref(),
        merged.body,
        merged.cover_file_id,
        merged.attachment_file_id,
    )
    .await?;
    tx.commit().await?;
    Ok(reloaded)
}

pub(crate) async fn update_post(
    state: &PortalState,
    id: Uuid,
    input: UpdatePostInput,
) -> Result<PostAdminDetailDto, AppError> {
    let cmd = input.validate()?;
    let updated = persist_post_update(state, id, cmd).await?;
    if matches!(
        updated.status,
        ContentStatus::Published | ContentStatus::Scheduled
    ) {
        state.public_cache.invalidate().await;
    }
    hydrate_admin_detail(state, updated).await
}
