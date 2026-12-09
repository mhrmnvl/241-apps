use platform_core::error::AppError;
use sqlx::PgPool;

use crate::modules::accounts::domain::{AccountLookupQuery, AccountLookupResponseDto};
use crate::modules::accounts::repo::queries;

pub async fn execute(
    pool: &PgPool,
    query: &AccountLookupQuery,
) -> Result<AccountLookupResponseDto, AppError> {
    let identifier_taken = match query
        .identifier
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        Some(ident) => queries::identifier_exists(pool, ident).await?,
        None => false,
    };
    let nik_owner_id = match query
        .nik
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        Some(nik) => queries::find_nik_owner(pool, nik)
            .await?
            .map(|id| id.to_string()),
        None => None,
    };
    Ok(AccountLookupResponseDto {
        identifier_taken,
        nik_owner_id,
    })
}
