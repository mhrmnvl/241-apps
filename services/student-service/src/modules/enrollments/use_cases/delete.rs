use service_kit::error::AppError;
use service_kit::ids::unique_batch;
use uuid::Uuid;

use crate::modules::enrollments::repo::commands;
use crate::state::StudentState;

pub(crate) async fn execute(state: &StudentState, ids: &[Uuid]) -> Result<(), AppError> {
    commands::soft_delete(&state.pool, &unique_batch(ids)?).await
}
