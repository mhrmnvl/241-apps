use jiff::Timestamp;
use serde_json::Value;
use service_kit::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use super::super::domain::{
    AdminSchoolProfileDto, SchoolProfileEditorialDto, SchoolProfileRecord, SchoolProfileRevision,
    assert_revision, to_admin_dto, validate_editorial,
};
use super::super::repo;
use crate::modules::files;
use crate::modules::media::{self, MediaOwnerColumn, SyncMediaUsageCommand};
use crate::shared::visibility::{
    extract_editorial_download_ids, extract_editorial_file_ids, extract_editorial_image_ids,
};
use crate::state::PortalState;

fn no_draft_conflict() -> AppError {
    AppError::conflict("NO_DRAFT")
}

fn serialize_editorial(editorial: &SchoolProfileEditorialDto) -> Result<Value, AppError> {
    serde_json::to_value(editorial)
        .map_err(|err| AppError::internal(format!("failed to serialize the profile: {err}")))
}

fn validate_stored_draft(raw: Value) -> Result<Value, AppError> {
    let parsed: SchoolProfileEditorialDto =
        serde_json::from_value(raw).map_err(|_| AppError::bad_request("INVALID_DRAFT"))?;
    let validated = validate_editorial(parsed)?;
    serialize_editorial(&validated)
}

async fn assert_profile_files_tx(
    tx: &mut Transaction<'_, Postgres>,
    editorial: &Value,
) -> Result<(), AppError> {
    files::assert_active_image_files_tx(tx, &extract_editorial_image_ids(editorial)).await?;
    files::assert_active_pdf_files_tx(tx, &extract_editorial_download_ids(editorial)).await
}

async fn lock_seen_profile_tx(
    tx: &mut Transaction<'_, Postgres>,
    seen: SchoolProfileRevision,
) -> Result<Option<SchoolProfileRecord>, AppError> {
    repo::acquire_profile_lock_tx(tx).await?;
    let row = repo::lock_default_profile_tx(tx).await?;
    assert_revision(row.as_ref(), seen)?;
    Ok(row)
}

pub(crate) async fn save_draft(
    state: &PortalState,
    actor_id: Uuid,
    seen: SchoolProfileRevision,
    input: SchoolProfileEditorialDto,
) -> Result<AdminSchoolProfileDto, AppError> {
    let validated = validate_editorial(input)?;
    let draft_json = serialize_editorial(&validated)?;

    let mut tx = state.pool.begin().await?;
    lock_seen_profile_tx(&mut tx, seen).await?;
    assert_profile_files_tx(&mut tx, &draft_json).await?;
    let row = repo::upsert_draft_tx(&mut tx, &draft_json, actor_id, Timestamp::now()).await?;
    tx.commit().await?;

    let snapshot = state.school_snapshot.get_snapshot().await;
    Ok(to_admin_dto(Some(&row), snapshot))
}

pub(crate) async fn publish_profile(
    state: &PortalState,
    actor_id: Uuid,
    seen: SchoolProfileRevision,
) -> Result<AdminSchoolProfileDto, AppError> {
    let mut tx = state.pool.begin().await?;
    let row = lock_seen_profile_tx(&mut tx, seen)
        .await?
        .ok_or_else(no_draft_conflict)?;
    let draft_val = row.draft.ok_or_else(no_draft_conflict)?;
    let published_json = validate_stored_draft(draft_val)?;
    assert_profile_files_tx(&mut tx, &published_json).await?;

    let updated =
        repo::publish_profile_tx(&mut tx, row.id, &published_json, actor_id, Timestamp::now())
            .await?;
    media::replace_usages_tx(
        &mut tx,
        SyncMediaUsageCommand {
            column: MediaOwnerColumn::ProfileId,
            owner_id: updated.id,
            body: None,
            cover_file_id: None,
            attachment_file_id: None,
            album_photo_file_ids: Vec::new(),
            profile_file_ids: extract_editorial_file_ids(&published_json),
        },
    )
    .await?;
    tx.commit().await?;

    state.public_cache.invalidate().await;
    let snapshot = state.school_snapshot.get_snapshot().await;
    Ok(to_admin_dto(Some(&updated), snapshot))
}

pub(crate) async fn discard_draft(
    state: &PortalState,
    seen: SchoolProfileRevision,
) -> Result<AdminSchoolProfileDto, AppError> {
    let mut tx = state.pool.begin().await?;
    lock_seen_profile_tx(&mut tx, seen).await?;
    let updated = repo::discard_draft_tx(&mut tx, Timestamp::now()).await?;
    tx.commit().await?;

    let snapshot = state.school_snapshot.get_snapshot().await;
    Ok(to_admin_dto(updated.as_ref(), snapshot))
}
