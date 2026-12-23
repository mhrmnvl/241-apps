use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::accounts::domain::AccountSummaryResponseDto;
use crate::modules::accounts::repo::queries;

pub async fn execute(pool: &PgPool, user_id: Uuid) -> Result<AccountSummaryResponseDto, AppError> {
    queries::find_account_summary(pool, user_id)
        .await?
        .ok_or_else(|| AppError::not_found("Akun tidak ditemukan"))
}
