use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::students::repo::queries;
use crate::platform::account_provisioning::AccountRecord;
use crate::state::StudentState;

pub(crate) async fn execute(
    state: &StudentState,
    id: Uuid,
    is_active: bool,
) -> Result<AccountRecord, AppError> {
    let user_id = queries::find_user_id_by_student_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("Data siswa tidak ditemukan"))?;
    state
        .account_provisioning
        .set_active(user_id, is_active)
        .await
}
