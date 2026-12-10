use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::payments::dto::StudentPaymentDto;
use crate::modules::payments::repo::reader;
use crate::state::FinanceState;

pub(in crate::modules::payments) async fn execute(
    state: &FinanceState,
    id: Uuid,
) -> Result<StudentPaymentDto, AppError> {
    let row = reader::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("Pembayaran tidak ditemukan"))?;
    Ok(StudentPaymentDto::from(row))
}
