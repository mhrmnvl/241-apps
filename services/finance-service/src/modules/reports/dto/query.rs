use jiff::civil::Date;
use serde::Deserialize;
use utoipa::IntoParams;
use uuid::Uuid;

use crate::modules::reports::domain::ExportFormat;
use crate::platform::student_lookup::StudentStatusFilter;
use crate::shared::enums::PayerKind;

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub struct ActivityReportQuery {
    pub date_from: Option<Date>,
    pub date_to: Option<Date>,
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub struct CashbookReportQuery {
    pub date_from: Option<Date>,
    pub date_to: Option<Date>,
    pub cash_account_id: Option<Uuid>,
    pub fund_id: Option<Uuid>,
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub struct FundCashbookReportQuery {
    pub date_from: Option<Date>,
    pub date_to: Option<Date>,
    pub fund_id: Option<Uuid>,
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub struct GeneralLedgerReportQuery {
    pub date_from: Option<Date>,
    pub date_to: Option<Date>,
    pub account_id: Option<Uuid>,
    pub fund_id: Option<Uuid>,
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub struct TrialBalanceReportQuery {
    pub date_from: Option<Date>,
    pub date_to: Option<Date>,
    pub as_of_date: Option<Date>,
    pub fund_id: Option<Uuid>,
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub struct BalanceSheetReportQuery {
    pub as_of_date: Option<Date>,
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub struct CashFlowReportQuery {
    pub date_from: Option<Date>,
    pub date_to: Option<Date>,
    pub fund_id: Option<Uuid>,
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub struct ArrearsReportQuery {
    pub as_of_date: Option<Date>,
    pub payer_kind: Option<PayerKind>,
    pub student_status: Option<StudentStatusFilter>,
    pub fund_id: Option<Uuid>,
    pub academic_year_id: Option<Uuid>,
    pub semester_id: Option<Uuid>,
    pub overdue_only: Option<bool>,
    pub search: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub struct StudentBillsReportQuery {
    pub as_of_date: Option<Date>,
    pub academic_year_id: Option<Uuid>,
    pub fund_id: Option<Uuid>,
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub struct SavingsRecapReportQuery {
    pub as_of_date: Option<Date>,
    pub search: Option<String>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub struct SavingsCardReportQuery {
    pub as_of_date: Option<Date>,
    pub date_from: Option<Date>,
    pub date_to: Option<Date>,
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub struct ExportReportQuery {
    #[param(value_type = Option<ExportFormat>)]
    pub format: Option<String>,
    pub date_from: Option<Date>,
    pub date_to: Option<Date>,
    pub as_of_date: Option<Date>,
    pub cash_account_id: Option<Uuid>,
    pub fund_id: Option<Uuid>,
    pub account_id: Option<Uuid>,
    pub payer_kind: Option<PayerKind>,
    pub student_status: Option<StudentStatusFilter>,
    pub academic_year_id: Option<Uuid>,
    pub semester_id: Option<Uuid>,
    pub overdue_only: Option<bool>,
    pub search: Option<String>,
    pub is_active: Option<bool>,
}
