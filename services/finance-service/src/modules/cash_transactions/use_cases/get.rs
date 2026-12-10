use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::cash_transactions::dto::CashTransactionDto;
use crate::modules::cash_transactions::repo::reader;
use crate::state::FinanceState;

pub(in crate::modules::cash_transactions) async fn execute(
    state: &FinanceState,
    id: Uuid,
) -> Result<CashTransactionDto, AppError> {
    let record = reader::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("Transaksi kas tidak ditemukan"))?;
    Ok(CashTransactionDto::from(record))
}
