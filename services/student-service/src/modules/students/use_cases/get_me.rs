use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::students::domain::StudentDto;
use crate::modules::students::repo::queries;
use crate::modules::students::use_cases::enrich::decorate_one;
use crate::state::StudentState;

pub(crate) async fn execute(state: &StudentState, user_id: Uuid) -> Result<StudentDto, AppError> {
    let row = queries::find_by_user_id_with_enrollments(&state.pool, user_id)
        .await?
        .ok_or_else(|| AppError::not_found("Akun ini tidak terhubung dengan data siswa"))?;
    decorate_one(state, row).await
}
