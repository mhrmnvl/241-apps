use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::enrollments::domain::EnrollmentDto;
use crate::modules::enrollments::repo::queries;
use crate::modules::enrollments::use_cases::enrich::decorate_one;
use crate::state::StudentState;

pub(crate) async fn execute(state: &StudentState, id: Uuid) -> Result<EnrollmentDto, AppError> {
    let row = queries::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found(format!("StudentEnrollment {id} not found")))?;
    decorate_one(state, row).await
}
