use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::incoming::domain::IncomingLetter;
use crate::modules::incoming::repo;
use crate::state::CorrespondenceState;

pub(crate) async fn execute(
    state: &CorrespondenceState,
    id: Uuid,
) -> Result<IncomingLetter, AppError> {
    repo::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("Surat masuk tidak ditemukan"))
}
