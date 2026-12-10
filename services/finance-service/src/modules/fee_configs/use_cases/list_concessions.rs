use platform_core::error::AppError;

use crate::modules::fee_configs::dto::{ListStudentFeeConcessionsQuery, StudentFeeConcessionDto};
use crate::modules::fee_configs::repo::concession_repo::list_concessions;
use crate::state::FinanceState;

pub(in crate::modules::fee_configs) async fn execute(
    state: &FinanceState,
    query: ListStudentFeeConcessionsQuery,
) -> Result<Vec<StudentFeeConcessionDto>, AppError> {
    let rows = list_concessions(
        &state.pool,
        query.user_id,
        query.fee_type_id,
        query.is_active,
    )
    .await?;
    Ok(rows
        .into_iter()
        .map(StudentFeeConcessionDto::from)
        .collect())
}
