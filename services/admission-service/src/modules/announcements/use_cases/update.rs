use jiff::Timestamp;
use platform_core::error::AppError;
use platform_core::patch::PatchField;
use uuid::Uuid;

use crate::modules::announcements::domain::{validate_content, validate_title};
use crate::modules::announcements::dto::{AnnouncementDto, UpdateAnnouncementRequest};
use crate::modules::announcements::repo;
use crate::state::AdmissionState;

pub(in crate::modules::announcements) async fn execute(
    state: &AdmissionState,
    _actor_id: Uuid,
    id: Uuid,
    req: UpdateAnnouncementRequest,
) -> Result<AnnouncementDto, AppError> {
    let existing = repo::reader::find_active_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("Pengumuman tidak ditemukan"))?;
    let title = match req.title {
        Some(raw) => validate_title(&raw)?,
        None => existing.title,
    };
    let content = match req.content {
        Some(raw) => validate_content(&raw)?,
        None => existing.content,
    };
    let wave_id = match req.wave_id {
        PatchField::Unchanged => existing.wave_id,
        PatchField::Clear => None,
        PatchField::Set(wid) => {
            if !repo::reader::wave_exists(&state.pool, wid).await? {
                return Err(AppError::bad_request_code(
                    "INVALID_REFERENCE",
                    "Gelombang pendaftaran tidak ditemukan",
                ));
            }
            Some(wid)
        }
    };
    let is_published = req.is_published.unwrap_or(existing.is_published);
    let published_at = if is_published && !existing.is_published {
        Some(Timestamp::now())
    } else {
        existing.published_at
    };
    let updated = repo::writer::update_announcement(
        &state.pool,
        id,
        &title,
        &content,
        wave_id,
        is_published,
        published_at,
    )
    .await?;
    Ok(AnnouncementDto::from(updated))
}
