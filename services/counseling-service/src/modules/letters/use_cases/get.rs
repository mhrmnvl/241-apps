use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::letters::repo;
use crate::modules::letters::use_cases::detail_mapper::load_and_map_letter_detail;
use crate::modules::letters::use_cases::dto::LetterDetailDto;
use crate::state::CounselingState;

pub(crate) async fn execute(
    state: &CounselingState,
    id: Uuid,
) -> Result<LetterDetailDto, AppError> {
    let record = repo::queries::find_letter_by_id(&state.pool, id).await?;
    load_and_map_letter_detail(state, record, true).await
}
