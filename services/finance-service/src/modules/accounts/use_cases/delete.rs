use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::accounts::domain::{
    assert_system_account_deletable, assert_usage_allows_delete,
};
use crate::modules::accounts::repo;
use crate::state::FinanceState;

pub(crate) async fn execute(state: &FinanceState, id: Uuid) -> Result<(), AppError> {
    let Some(existing) = repo::find_account_by_id_tx(&state.pool, id).await? else {
        return Err(AppError::not_found("Akun tidak ditemukan"));
    };
    assert_system_account_deletable(&existing)?;
    let usage = repo::get_usage(&state.pool, id).await?;
    assert_usage_allows_delete(&usage)?;
    repo::soft_delete(&state.pool, id).await
}
