use chrono::Utc;
use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::announcements::domain::{validate_content, validate_title};
use crate::modules::announcements::dto::{AnnouncementDto, CreateAnnouncementRequest};
use crate::modules::announcements::repo;
use crate::state::AdmissionState;

pub(in crate::modules::announcements) async fn execute(
    state: &AdmissionState,
    actor_id: Uuid,
    req: CreateAnnouncementRequest,
) -> Result<AnnouncementDto, AppError> {
    let title = validate_title(&req.title)?;
    let content = validate_content(&req.content)?;
    if let Some(wave_id) = req.wave_id
        && !repo::reader::wave_exists(&state.pool, wave_id).await?
    {
        return Err(AppError::bad_request_code(
            "INVALID_REFERENCE",
            "Gelombang pendaftaran tidak ditemukan",
        ));
    }
    let is_published = req.is_published.unwrap_or(false);
    let published_at = is_published.then(Utc::now);
    let created = repo::writer::create_announcement(
        &state.pool,
        &title,
        &content,
        req.wave_id,
        is_published,
        published_at,
        actor_id,
    )
    .await?;
    Ok(AnnouncementDto::from(created))
}
