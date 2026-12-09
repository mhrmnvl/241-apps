use platform_core::error::AppError;

use crate::modules::templates::domain::{LetterTemplate, ListTemplatesFilter};
use crate::modules::templates::repo;
use crate::state::CorrespondenceState;

pub(crate) async fn execute(
    state: &CorrespondenceState,
    filter: ListTemplatesFilter,
) -> Result<Vec<LetterTemplate>, AppError> {
    let normalized = filter.normalize()?;
    repo::list(&state.pool, &normalized).await
}
