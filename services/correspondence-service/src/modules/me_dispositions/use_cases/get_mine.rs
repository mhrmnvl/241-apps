use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::me_dispositions::domain::MyDisposition;
use crate::modules::me_dispositions::repo;
use crate::state::CorrespondenceState;

pub(crate) async fn execute(
    state: &CorrespondenceState,
    user: &AuthenticatedUser,
    id: Uuid,
) -> Result<MyDisposition, AppError> {
    let assignee_user_id = user.user_uuid()?;
    repo::find_mine_by_id(&state.pool, id, assignee_user_id)
        .await?
        .ok_or_else(|| AppError::not_found("Disposisi tidak ditemukan"))
}
