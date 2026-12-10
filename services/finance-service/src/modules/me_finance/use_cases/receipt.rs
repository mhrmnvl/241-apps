use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::payments::dto::PaymentReceiptDto;
use crate::modules::payments::get_payment_receipt;
use crate::state::FinanceState;

pub(in crate::modules::me_finance) async fn execute(
    state: &FinanceState,
    payment_id: Uuid,
    user_id: Uuid,
) -> Result<PaymentReceiptDto, AppError> {
    get_payment_receipt(state, payment_id, Some(user_id)).await
}
