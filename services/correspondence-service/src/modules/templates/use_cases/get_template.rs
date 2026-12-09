use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::templates::domain::LetterTemplate;
use crate::modules::templates::repo;
use crate::state::CorrespondenceState;

pub(crate) async fn execute(
    state: &CorrespondenceState,
    id: Uuid,
) -> Result<LetterTemplate, AppError> {
    repo::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("Template surat tidak ditemukan"))
}
