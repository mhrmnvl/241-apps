use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::activities::repo;
use crate::modules::activities::use_cases::{ActivityDetailDto, map_activity_detail};
use crate::state::CounselingState;

pub(crate) async fn execute(
    state: &CounselingState,
    id: Uuid,
) -> Result<ActivityDetailDto, AppError> {
    let record = repo::activities::find_by_id(&state.pool, id).await?;
    let documents = repo::documents::list_for_activity(&state.pool, id).await?;
    let linked_letters = repo::activities::list_linked_letters(&state.pool, id).await?;
    Ok(map_activity_detail(record, documents, linked_letters))
}
