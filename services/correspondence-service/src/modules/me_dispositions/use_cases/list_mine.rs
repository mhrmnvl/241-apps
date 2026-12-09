use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;

use crate::modules::me_dispositions::domain::{ListMyDispositionsFilter, MyDisposition};
use crate::modules::me_dispositions::repo;
use crate::state::CorrespondenceState;

pub(crate) async fn execute(
    state: &CorrespondenceState,
    user: &AuthenticatedUser,
    filter: ListMyDispositionsFilter,
) -> Result<(Vec<MyDisposition>, i64, i64, i64), AppError> {
    let assignee_user_id = user.user_uuid()?;
    let normalized = filter.normalize()?;
    let (items, total) = repo::list_mine(&state.pool, assignee_user_id, &normalized).await?;
    Ok((items, total, normalized.page, normalized.limit))
}
