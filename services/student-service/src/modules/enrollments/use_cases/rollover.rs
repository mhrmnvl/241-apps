use platform_core::error::AppError;

use crate::modules::enrollments::domain::{Placement, RolloverEnrollmentsInput, RolloverResultDto};
use crate::modules::enrollments::repo::tx_queries;
use crate::modules::enrollments::use_cases::place::place_in_tx;
use crate::state::StudentState;

pub(crate) async fn execute(
    state: &StudentState,
    input: &RolloverEnrollmentsInput,
) -> Result<RolloverResultDto, AppError> {
    let mut tx = state.pool.begin().await?;
    let rows: Vec<Placement> = tx_queries::list_active_classes(&mut tx, input.source_semester_id)
        .await?
        .into_iter()
        .filter_map(|(student_id, source_classroom_id)| {
            Some(Placement {
                student_id,
                classroom_id: *input.classroom_id_map.get(&source_classroom_id)?,
                semester_id: input.target_semester_id,
            })
        })
        .collect();
    let outcome = place_in_tx(&mut tx, &rows, None).await?;
    tx.commit().await?;
    Ok(RolloverResultDto {
        created: outcome.placed.len(),
        skipped: outcome.already_enrolled.len(),
    })
}
