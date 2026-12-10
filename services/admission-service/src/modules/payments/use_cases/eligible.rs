use platform_core::error::AppError;

use crate::modules::payments::domain::dto::{EligibleApplicationDto, EligibleApplicationsQuery};
use crate::modules::payments::repo::queue::find_eligible_applications;
use crate::state::AdmissionState;

const ELIGIBLE_LIMIT: i64 = 20;

pub(in crate::modules::payments) async fn execute(
    state: &AdmissionState,
    query: EligibleApplicationsQuery,
) -> Result<Vec<EligibleApplicationDto>, AppError> {
    find_eligible_applications(&state.pool, query.search.as_deref(), ELIGIBLE_LIMIT).await
}
