use chrono::NaiveDate;
use platform_core::error::AppError;
use uuid::Uuid;

use super::activity::{self, GetActivityInput};
use super::arrears::{self, GetArrearsInput};
use super::balance_sheet::{self, GetBalanceSheetInput};
use super::cash_flow::{self, GetCashFlowInput};
use super::cashbook::{self, GetCashbookInput};
use super::fund_cashbook::{self, GetFundCashbookInput};
use super::general_ledger::{self, GetGeneralLedgerInput};
use super::savings_recap::{self, GetSavingsRecapInput};
use super::trial_balance::{self, GetTrialBalanceInput};
use crate::modules::reports::domain::{
    ReportExportPayload, ReportType, build_export_filename, parse_export_format, parse_report_type,
};
use crate::modules::reports::excel::build_report_workbook;
use crate::platform::identity_lookup::SchoolProfileRef;
use crate::platform::student_lookup::StudentStatusFilter;
use crate::shared::enums::PayerKind;
use crate::state::FinanceState;

#[derive(Debug, Clone, Default)]
pub(crate) struct ExportReportInput {
    pub report_type: String,
    pub format: Option<String>,
    pub from_date: Option<NaiveDate>,
    pub to_date: Option<NaiveDate>,
    pub as_of_date: Option<NaiveDate>,
    pub cash_account_id: Option<Uuid>,
    pub fund_id: Option<Uuid>,
    pub account_id: Option<Uuid>,
    pub payer_kind: Option<PayerKind>,
    pub student_status: Option<StudentStatusFilter>,
    pub academic_year_id: Option<Uuid>,
    pub semester_id: Option<Uuid>,
    pub overdue_only: bool,
    pub search: Option<String>,
    pub is_active: Option<bool>,
}

pub(crate) struct ExportReportResult {
    pub bytes: Vec<u8>,
    pub filename: String,
}

pub(crate) async fn execute(
    state: &FinanceState,
    input: ExportReportInput,
) -> Result<ExportReportResult, AppError> {
    let report_type = parse_report_type(&input.report_type)?;
    let format = parse_export_format(input.format.as_deref())?;
    let (payload_res, profile) = tokio::join!(
        load_payload(state, report_type, input),
        load_school_profile_fail_soft(state),
    );
    let payload = payload_res?;
    let bytes = build_report_workbook(&payload, profile.as_ref())?;
    let filename = build_export_filename(&payload, format);
    Ok(ExportReportResult { bytes, filename })
}

async fn load_school_profile_fail_soft(state: &FinanceState) -> Option<SchoolProfileRef> {
    match state.identity_lookup.get_school_profile().await {
        Ok(profile) => profile,
        Err(err) => {
            tracing::warn!(error = %err, "school profile lookup failed for report export; using default header");
            None
        }
    }
}

async fn load_payload(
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
