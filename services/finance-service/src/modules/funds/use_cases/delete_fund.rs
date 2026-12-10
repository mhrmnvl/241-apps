use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::funds::domain::{
    assert_system_fund_deletable, assert_usage_allows_fund_delete,
};
use crate::modules::funds::repo::fund_repo;
use crate::state::FinanceState;

pub(crate) async fn execute(state: &FinanceState, id: Uuid) -> Result<(), AppError> {
    let Some(existing) = fund_repo::find_fund_by_id_tx(&state.pool, id).await? else {
        return Err(AppError::not_found("Dana tidak ditemukan"));
    };
    assert_system_fund_deletable(&existing)?;
    let usage = fund_repo::get_usage(&state.pool, id).await?;
    assert_usage_allows_fund_delete(&usage)?;
    fund_repo::soft_delete(&state.pool, id).await
}
