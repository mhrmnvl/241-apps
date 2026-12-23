use jiff::Timestamp;
use platform_core::error::AppError;
use platform_core::pagination::{NormalizedPagination, PaginationParams};
use platform_core::patch::PatchField;
use platform_core::response::PaginatedResponse;
use platform_core::sql::contains_pattern;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use super::super::domain::{
    AdminAgendaListQuery, AgendaAdminDto, AgendaRecord, CreateAgendaInput, UpdateAgendaInput,
    ValidatedAgendaUpdate, apply_patch, to_admin_dto, validate_time_range,
};
use super::super::repo::commands::{InsertAgendaParams, UpdateAgendaParams};
use super::super::repo::queries::AdminAgendaFilter;
use super::super::repo::{commands, queries, slugs};
use super::{invalidate_if_visible, sync_agenda_media_tx};
use crate::modules::files;
use crate::shared::slug::to_unique_slug;
use crate::shared::visibility::extract_media_ids;
use crate::state::PortalState;

pub(super) fn version_conflict() -> AppError {
    AppError::conflict("CONCURRENT_MODIFICATION")
}

pub(super) async fn lock_and_check_version_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    expected_version: i32,
) -> Result<AgendaRecord, AppError> {
    let existing = queries::lock_active_agenda_tx(tx, id)
        .await?
        .ok_or_else(|| AppError::not_found("AGENDA_NOT_FOUND"))?;
    if existing.version != expected_version {
        return Err(version_conflict());
    }
    Ok(existing)
}

pub(crate) async fn list_admin_agendas(
    state: &PortalState,
    query: AdminAgendaListQuery,
) -> Result<PaginatedResponse<AgendaAdminDto>, AppError> {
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
    let filter = AdminAgendaFilter {
        status: query.status,
        search_pattern: search_pattern.as_deref(),
        include_deleted: query.include_deleted.unwrap_or(false),
    };
    let (rows, total) = queries::find_admin_agendas(&state.pool, &filter, limit, offset).await?;
    let items = rows.into_iter().map(to_admin_dto).collect();
    Ok(PaginatedResponse::new(items, total, page, limit))
}

pub(crate) async fn get_admin_agenda(
    state: &PortalState,
    id: Uuid,
) -> Result<AgendaAdminDto, AppError> {
    let row = queries::find_active_agenda_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("AGENDA_NOT_FOUND"))?;
    Ok(to_admin_dto(row))
}

pub(crate) async fn create_agenda(
    state: &PortalState,
    actor_id: Uuid,
    input: CreateAgendaInput,
) -> Result<AgendaAdminDto, AppError> {
    let cmd = input.validate()?;
    let mut tx = state.pool.begin().await?;
    slugs::acquire_agenda_slug_lock_tx(&mut tx, &cmd.base_slug).await?;
    let taken = slugs::find_taken_agenda_slugs_tx(&mut tx, &cmd.base_slug).await?;
    let slug = to_unique_slug(&cmd.base_slug, &taken)?;
    let required_files: Vec<Uuid> = cmd.cover_file_id.into_iter().collect();
    let body_media_ids = extract_media_ids(&cmd.description);
    files::assert_active_files_tx(&mut tx, &required_files, &body_media_ids).await?;
    let created = commands::insert_agenda_tx(
        &mut tx,
        InsertAgendaParams {
            title: &cmd.title,
            slug: &slug,
            description: &cmd.description,
            start_time: cmd.start_time,
            end_time: cmd.end_time,
            location: &cmd.location,
            cover_file_id: cmd.cover_file_id,
            author_id: actor_id,
        },
    )
    .await?;
    sync_agenda_media_tx(&mut tx, created.id, cmd.description, created.cover_file_id).await?;
    tx.commit().await?;
    Ok(to_admin_dto(created))
}

async fn resolve_agenda_slug_tx(
    tx: &mut Transaction<'_, Postgres>,
    existing: &AgendaRecord,
    requested_slug: Option<&str>,
) -> Result<String, AppError> {
    let Some(next_slug) = requested_slug else {
        return Ok(existing.slug.clone());
    };
    if next_slug == existing.slug {
        return Ok(existing.slug.clone());
    }
    slugs::acquire_agenda_slug_lock_tx(tx, next_slug).await?;
    slugs::assert_explicit_slug_available_tx(tx, next_slug, existing.id).await?;
    Ok(next_slug.to_owned())
}

async fn persist_agenda_update(
    state: &PortalState,
    id: Uuid,
    cmd: ValidatedAgendaUpdate,
) -> Result<AgendaRecord, AppError> {
    let mut tx = state.pool.begin().await?;
    let existing = lock_and_check_version_tx(&mut tx, id, cmd.version).await?;
    let start_time = cmd.start_time.unwrap_or(existing.start_time);
    let end_time = cmd.end_time.unwrap_or(existing.end_time);
    validate_time_range(start_time, end_time)?;
    let slug = resolve_agenda_slug_tx(&mut tx, &existing, cmd.slug.as_deref()).await?;
    let required_files: Vec<Uuid> = match cmd.cover_file_id {
        PatchField::Set(cover_id) => vec![cover_id],
        _ => Vec::new(),
    };
    let title = cmd.title.unwrap_or(existing.title);
    let description = cmd.description.unwrap_or(existing.description);
    let location = cmd.location.unwrap_or(existing.location);
    let cover_file_id = apply_patch(existing.cover_file_id, cmd.cover_file_id);
    let body_media_ids = extract_media_ids(&description);
    files::assert_active_files_tx(&mut tx, &required_files, &body_media_ids).await?;
    let updated = commands::update_agenda_fields_tx(
        &mut tx,
        UpdateAgendaParams {
            id,
            expected_version: cmd.version,
            title: &title,
            slug: &slug,
            description: &description,
            start_time,
            end_time,
            location: &location,
            cover_file_id,
            now: Timestamp::now(),
        },
    )
    .await?
    .ok_or_else(version_conflict)?;
    sync_agenda_media_tx(&mut tx, updated.id, description, updated.cover_file_id).await?;
    tx.commit().await?;
    Ok(updated)
}

pub(crate) async fn update_agenda(
    state: &PortalState,
    id: Uuid,
    input: UpdateAgendaInput,
) -> Result<AgendaAdminDto, AppError> {
    let cmd = input.validate()?;
    let updated = persist_agenda_update(state, id, cmd).await?;
    invalidate_if_visible(state, updated.status).await;
    Ok(to_admin_dto(updated))
}
