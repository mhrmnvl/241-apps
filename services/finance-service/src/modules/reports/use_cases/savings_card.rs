use chrono::NaiveDate;
use platform_core::error::AppError;
use uuid::Uuid;

use super::payer_single::find_student_by_user_id;
use crate::modules::reports::domain::{
    SavingsCardReport, build_savings_card_report, resolve_as_of_date,
};
use crate::modules::reports::repo::stage2_savings_reader::read_all_savings_transactions_by_account_id;
use crate::modules::savings::find_account_by_user_id;
use crate::state::FinanceState;

#[derive(Debug, Clone)]
pub(crate) struct GetSavingsCardInput {
    pub user_id: Uuid,
    pub as_of_date: Option<NaiveDate>,
    pub from_date: Option<NaiveDate>,
    pub to_date: Option<NaiveDate>,
}

pub(crate) async fn execute(
    state: &FinanceState,
    input: GetSavingsCardInput,
) -> Result<SavingsCardReport, AppError> {
    if let (Some(from), Some(to)) = (input.from_date, input.to_date)
        && from > to
    {
        return Err(AppError::bad_request("fromDate tidak boleh setelah toDate"));
    }
    let as_of_date = resolve_as_of_date(input.as_of_date, state.tz);
    let (account_res, student_res) = tokio::join!(
        find_account_by_user_id(&state.pool, input.user_id),
        find_student_by_user_id(state, input.user_id),
    );
    let account = account_res?;
    let student = match (account.is_some(), student_res) {
        (_, Ok(student)) => student,
        (true, Err(err)) => {
            tracing::warn!(
                user_id = %input.user_id,
                error = %err,
                "student lookup failed for savings card; falling back to local account"
            );
            None
        }
        (false, Err(err)) => return Err(err),
    };
    if account.is_none() && student.is_none() {
        return Err(AppError::not_found(
            "Rekening tabungan santri tidak ditemukan",
        ));
    }

    let transactions = match account.as_ref() {
        Some(acc) => {
            read_all_savings_transactions_by_account_id(
                &state.pool,
                acc.id,
                input.from_date,
                input.to_date,
            )
            .await?
        }
        None => Vec::new(),
    };

    Ok(build_savings_card_report(
        as_of_date,
        input.user_id,
        student.as_ref(),
        account.as_ref(),
        transactions,
    ))
}
