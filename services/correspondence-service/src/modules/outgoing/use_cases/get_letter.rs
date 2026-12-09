use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::outgoing::domain::OutgoingLetter;
use crate::modules::outgoing::repo;
use crate::state::CorrespondenceState;

pub(crate) async fn execute(
    state: &CorrespondenceState,
    id: Uuid,
) -> Result<OutgoingLetter, AppError> {
    repo::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("Surat keluar tidak ditemukan"))
}
