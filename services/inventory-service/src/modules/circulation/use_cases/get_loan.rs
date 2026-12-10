use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::circulation::domain::InventoryLoanDto;
use crate::modules::circulation::repo;

pub(in crate::modules::circulation) async fn execute(
    pool: &PgPool,
    id: Uuid,
) -> Result<InventoryLoanDto, AppError> {
    let mut conn = pool.acquire().await?;
    repo::loan_queries::get_loan(&mut conn, id)
        .await?
        .ok_or_else(|| AppError::not_found("Data peminjaman tidak ditemukan"))
}
