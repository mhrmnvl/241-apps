use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::students::domain::StudentDto;
use crate::modules::students::repo::queries;
use crate::modules::students::use_cases::enrich::decorate_one;
use crate::state::StudentState;

pub(crate) async fn execute(state: &StudentState, id: Uuid) -> Result<StudentDto, AppError> {
    let row = queries::find_by_id_with_enrollments(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("Data siswa tidak ditemukan"))?;
    decorate_one(state, row).await
}
