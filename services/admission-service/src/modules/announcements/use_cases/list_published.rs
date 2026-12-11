use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::announcements::dto::AnnouncementDto;
use crate::modules::announcements::repo;
use crate::state::AdmissionState;

pub(in crate::modules::announcements) async fn execute(
    state: &AdmissionState,
    user_id: Uuid,
) -> Result<Vec<AnnouncementDto>, AppError> {
    let rows = repo::reader::find_published_for_user(&state.pool, user_id).await?;
    Ok(rows.into_iter().map(AnnouncementDto::from).collect())
}
