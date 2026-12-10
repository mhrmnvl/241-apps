use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::bills::dto::StudentBillDto;
use crate::modules::bills::repo::reader::find_by_id;
use crate::state::FinanceState;

pub(in crate::modules::bills) async fn execute(
    state: &FinanceState,
    id: Uuid,
) -> Result<StudentBillDto, AppError> {
    let bill = find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("Tagihan tidak ditemukan"))?;
    Ok(StudentBillDto::from(bill))
}
