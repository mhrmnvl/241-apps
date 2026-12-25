use platform_core::error::AppError;

use super::activity::{self, GetActivityInput};
use super::arrears::{self, GetArrearsInput};
use super::balance_sheet::{self, GetBalanceSheetInput};
use super::cash_flow::{self, GetCashFlowInput};
use super::cashbook::{self, GetCashbookInput};
use super::export_report::ExportReportInput;
use super::fund_cashbook::{self, GetFundCashbookInput};
use super::general_ledger::{self, GetGeneralLedgerInput};
use super::savings_recap::{self, GetSavingsRecapInput};
use super::trial_balance::{self, GetTrialBalanceInput};
use crate::modules::reports::domain::{ReportExportPayload, ReportType};
use crate::state::FinanceState;

pub(super) async fn load_payload(
    state: &FinanceState,
    report_type: ReportType,
    input: ExportReportInput,
) -> Result<ReportExportPayload, AppError> {
    match report_type {
        ReportType::Cashbook | ReportType::FundCashbook | ReportType::CashFlow => {
            load_cash_payload(state, report_type, &input).await
        }
        ReportType::GeneralLedger
        | ReportType::TrialBalance
        | ReportType::Activity
        | ReportType::BalanceSheet => load_accounting_payload(state, report_type, &input).await,
        ReportType::Arrears | ReportType::SavingsRecap => {
            load_stage2_payload(state, report_type, input).await
        }
    }
}

async fn load_cash_payload(
    state: &FinanceState,
    report_type: ReportType,
    i: &ExportReportInput,
) -> Result<ReportExportPayload, AppError> {
    let (from_date, to_date, fund_id) = (i.from_date, i.to_date, i.fund_id);
    match report_type {
        ReportType::Cashbook => {
            let inp = GetCashbookInput {
                from_date,
                to_date,
                cash_account_id: i.cash_account_id,
                fund_id,
            };
            Ok(ReportExportPayload::Cashbook(
                cashbook::execute(state, inp).await?,
            ))
        }
        ReportType::FundCashbook => {
            let inp = GetFundCashbookInput {
                from_date,
                to_date,
                fund_id,
            };
            Ok(ReportExportPayload::FundCashbook(
                fund_cashbook::execute(state, inp).await?,
            ))
        }
        _ => {
            let inp = GetCashFlowInput {
                from_date,
                to_date,
                fund_id,
            };
            Ok(ReportExportPayload::CashFlow(
                cash_flow::execute(state, inp).await?,
            ))
        }
    }
}

async fn load_accounting_payload(
    state: &FinanceState,
    report_type: ReportType,
    i: &ExportReportInput,
) -> Result<ReportExportPayload, AppError> {
    let (from_date, to_date, fund_id) = (i.from_date, i.to_date, i.fund_id);
    match report_type {
        ReportType::GeneralLedger => {
            let inp = GetGeneralLedgerInput {
                from_date,
                to_date,
                account_id: i.account_id,
                fund_id,
            };
            Ok(ReportExportPayload::GeneralLedger(
                general_ledger::execute(state, inp).await?,
            ))
        }
        ReportType::TrialBalance => {
            let inp = GetTrialBalanceInput {
                from_date,
                to_date,
                as_of_date: i.as_of_date,
                fund_id,
            };
            Ok(ReportExportPayload::TrialBalance(
                trial_balance::execute(state, inp).await?,
            ))
        }
        ReportType::Activity => {
            let inp = GetActivityInput { from_date, to_date };
            Ok(ReportExportPayload::Activity(
                activity::execute(state, inp).await?,
            ))
        }
        _ => {
            let inp = GetBalanceSheetInput {
                as_of_date: i.as_of_date.or(to_date),
            };
            Ok(ReportExportPayload::BalanceSheet(
                balance_sheet::execute(state, inp).await?,
            ))
        }
    }
}

async fn load_stage2_payload(
    state: &FinanceState,
    report_type: ReportType,
    i: ExportReportInput,
) -> Result<ReportExportPayload, AppError> {
    let as_of_date = i.as_of_date.or(i.to_date);
    if report_type == ReportType::Arrears {
        let inp = GetArrearsInput {
            as_of_date,
            payer_kind: i.payer_kind,
            student_status: i.student_status,
            fund_id: i.fund_id,
            academic_year_id: i.academic_year_id,
            semester_id: i.semester_id,
            overdue_only: i.overdue_only,
            search: i.search,
        };
        Ok(ReportExportPayload::Arrears(
            arrears::execute(state, inp).await?,
        ))
    } else {
        let inp = GetSavingsRecapInput {
            as_of_date,
            search: i.search,
            is_active: i.is_active,
        };
        Ok(ReportExportPayload::SavingsRecap(
            savings_recap::execute(state, inp).await?,
        ))
    }
}
