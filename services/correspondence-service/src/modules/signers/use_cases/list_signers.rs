use platform_core::error::AppError;

use crate::modules::signers::domain::CorrespondenceSigner;
use crate::modules::signers::repo;
use crate::state::CorrespondenceState;

pub(crate) async fn execute(
    state: &CorrespondenceState,
    is_active: Option<bool>,
) -> Result<Vec<CorrespondenceSigner>, AppError> {
    repo::list(&state.pool, is_active).await
}
