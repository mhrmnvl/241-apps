use platform_core::error::AppError;

use crate::modules::enrollments::domain::{RolloverEnrollmentsInput, RolloverResultDto};
use crate::modules::enrollments::repo::internal_counts;
use crate::state::StudentState;

pub(crate) async fn execute(
    state: &StudentState,
    input: &RolloverEnrollmentsInput,
) -> Result<RolloverResultDto, AppError> {
    internal_counts::rollover_to_semester(
        &state.pool,
        input.source_semester_id,
        input.target_semester_id,
        &input.classroom_id_map,
    )
    .await
}
