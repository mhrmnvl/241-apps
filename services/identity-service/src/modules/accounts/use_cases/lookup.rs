use platform_core::error::AppError;
use platform_core::provisioning::MAX_ACCOUNT_LOOKUPS;
use sqlx::PgPool;

use crate::modules::accounts::domain::{AccountLookupQuery, AccountLookupResponseDto};
use crate::modules::accounts::repo::queries;

pub async fn execute(
    pool: &PgPool,
    accounts: &[AccountLookupQuery],
) -> Result<Vec<AccountLookupResponseDto>, AppError> {
    if accounts.len() > MAX_ACCOUNT_LOOKUPS {
        return Err(AppError::bad_request("TOO_MANY_IDS").with("max", MAX_ACCOUNT_LOOKUPS));
    }
    queries::look_up_accounts(pool, accounts).await
}
