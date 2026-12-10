use chrono::NaiveDate;
use platform_core::error::AppError;
use uuid::Uuid;

use super::payer_single::find_optional_payer_by_user_id;
use crate::modules::bills::list_bills_for_payer;
use crate::modules::payments::list_payments_for_payer;
use crate::modules::reports::domain::{
    PayerDirectoryEntry, StudentBillsReport, build_student_bills_report, resolve_as_of_date,
};
use crate::shared::enums::PayerKind;
use crate::state::FinanceState;

#[derive(Debug, Clone)]
pub(crate) struct GetStudentBillsInput {
    pub user_id: Uuid,
    pub as_of_date: Option<NaiveDate>,
    pub academic_year_id: Option<Uuid>,
    pub fund_id: Option<Uuid>,
}

pub(crate) async fn execute(
    state: &FinanceState,
    input: GetStudentBillsInput,
) -> Result<StudentBillsReport, AppError> {
    let as_of_date = resolve_as_of_date(input.as_of_date, state.tz);
    let (bills, payments) = tokio::try_join!(
        list_bills_for_payer(
            &state.pool,
            input.user_id,
            input.academic_year_id,
            input.fund_id,
        ),
        list_payments_for_payer(&state.pool, input.user_id),
    )?;

    let payer_info = match find_optional_payer_by_user_id(state, input.user_id, &bills).await {
        Some(entry) => entry,
        None if payments.is_empty() => {
            return Err(AppError::not_found("Pembayar tidak ditemukan"));
        }
        None => PayerDirectoryEntry {
            user_id: input.user_id,
            payer_kind: PayerKind::Student,
            name: String::new(),
            nis: None,
            registration_number: None,
            payer_code: String::new(),
            grade_name: None,
            wave_name: None,
            student_id: None,
            admission_application_id: None,
            student_status: None,
        },
    };

    Ok(build_student_bills_report(
        as_of_date,
        payer_info,
        bills,
        payments,
        input.fund_id,
    ))
}
