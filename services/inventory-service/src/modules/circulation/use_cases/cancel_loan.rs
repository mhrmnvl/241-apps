use service_kit::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::approvals::cancel_loan_request;
use crate::modules::circulation::domain::InventoryLoanDto;
use crate::modules::circulation::repo;

pub(in crate::modules::circulation) async fn execute(
    pool: &PgPool,
    loan_id: Uuid,
    caller_id: Uuid,
) -> Result<InventoryLoanDto, AppError> {
    let mut tx = pool.begin().await?;
    cancel_loan_request(&mut tx, loan_id, caller_id).await?;
    let loan = repo::loan_queries::get_loan(&mut tx, loan_id)
        .await?
        .ok_or_else(|| AppError::internal("cancelled loan missing after update"))?;
    tx.commit().await?;
    Ok(loan)
}
