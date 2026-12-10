use platform_core::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use super::super::domain::{
    CreatePostInput, PostAdminDetailDto, PostRecord, ValidatedPostCreate, to_admin_detail_dto,
};
use super::super::repo::{commands, slugs};
use super::{author_name_for, resolve_author_names};
use crate::modules::files;
use crate::modules::media::{self, MediaOwnerColumn, SyncMediaUsageCommand};
use crate::modules::taxonomy::{self, PostTagRefDto};
use crate::shared::slug::to_unique_slug;
use crate::state::PortalState;

async fn validate_referenced_files(
    state: &PortalState,
    cmd: &ValidatedPostCreate,
) -> Result<(), AppError> {
    if let Some(cover_id) = cmd.cover_file_id {
        files::assert_active_file(&state.pool, cover_id).await?;
    }
    if let Some(attachment_id) = cmd.attachment_file_id {
        files::assert_active_file(&state.pool, attachment_id).await?;
    }
    Ok(())
}

async fn write_post_relations_tx(
    tx: &mut Transaction<'_, Postgres>,
    post_id: Uuid,
    tag_names: &[String],
    body: String,
    cover_file_id: Option<Uuid>,
    attachment_file_id: Option<Uuid>,
) -> Result<(PostRecord, Vec<PostTagRefDto>), AppError> {
    let tags = taxonomy::resolve_or_create_tags_tx(tx, tag_names).await?;
    let tag_ids: Vec<Uuid> = tags.iter().map(|t| t.id).collect();
    taxonomy::set_post_tags_tx(tx, post_id, &tag_ids).await?;
    media::replace_usages_tx(
        tx,
        SyncMediaUsageCommand {
            column: MediaOwnerColumn::PostId,
            owner_id: post_id,
            body: Some(body),
            cover_file_id,
            attachment_file_id,
            album_photo_file_ids: Vec::new(),
            profile_file_ids: Vec::new(),
        },
    )
    .await?;
    let created = commands::find_post_by_id_tx(tx, post_id)
        .await?
        .ok_or_else(|| AppError::internal("Gagal memuat konten yang baru dibuat"))?;
    Ok((created, tags))
}

async fn persist_new_post(
    state: &PortalState,
    actor_id: Uuid,
    cmd: ValidatedPostCreate,
) -> Result<(PostRecord, Vec<PostTagRefDto>), AppError> {
    let mut tx = state.pool.begin().await?;
    if let Some(cid) = cmd.category_id
        && !commands::category_is_active_tx(&mut tx, cid).await?
    {
        return Err(AppError::bad_request_code(
            "INVALID_CATEGORY",
            "Kategori konten tidak ditemukan atau sudah dihapus",
        ));
    }
    slugs::acquire_post_slug_lock_tx(&mut tx, cmd.post_type, &cmd.base_slug).await?;
    let taken = slugs::find_taken_post_slugs_tx(&mut tx, cmd.post_type, &cmd.base_slug).await?;
    let slug = to_unique_slug(&cmd.base_slug, &taken)?;
    let post_id = commands::insert_post_tx(
        &mut tx,
        commands::InsertPostParams {
            post_type: cmd.post_type,
            title: &cmd.title,
            slug: &slug,
            summary: &cmd.summary,
            body: &cmd.body,
            cover_file_id: cmd.cover_file_id,
            cover_alt_text: cmd.cover_alt_text.as_deref(),
            category_id: cmd.category_id,
            expires_at: cmd.expires_at,
            attachment_file_id: cmd.attachment_file_id,
            meta_title: cmd.meta_title.as_deref(),
            meta_description: cmd.meta_description.as_deref(),
            author_id: actor_id,
        },
    )
    .await?;
    let (created, tags) = write_post_relations_tx(
        &mut tx,
        post_id,
        &cmd.tags,
        cmd.body,
        cmd.cover_file_id,
        cmd.attachment_file_id,
    )
    .await?;
    tx.commit().await?;
    Ok((created, tags))
}

pub(crate) async fn create_post(
    state: &PortalState,
    actor_id: Uuid,
    input: CreatePostInput,
) -> Result<PostAdminDetailDto, AppError> {
    let cmd = input.validate()?;
    validate_referenced_files(state, &cmd).await?;
    let (created, tags) = persist_new_post(state, actor_id, cmd).await?;
    let names = resolve_author_names(state.profile_lookup.as_ref(), &[created.author_id]).await;
    let author_name = author_name_for(&names, created.author_id);
    Ok(to_admin_detail_dto(created, author_name, tags))
}
