use jiff::civil::Date;
use serde::Deserialize;
use utoipa::IntoParams;
use uuid::Uuid;

use crate::clients::student_lookup::StudentStatusFilter;
use crate::modules::reports::domain::ExportFormat;
use crate::shared::enums::PayerKind;

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ActivityReportQuery {
    pub from_date: Option<Date>,
    pub to_date: Option<Date>,
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CashbookReportQuery {
    pub from_date: Option<Date>,
    pub to_date: Option<Date>,
    pub cash_account_id: Option<Uuid>,
    pub fund_id: Option<Uuid>,
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FundCashbookReportQuery {
    pub from_date: Option<Date>,
    pub to_date: Option<Date>,
    pub fund_id: Option<Uuid>,
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GeneralLedgerReportQuery {
    pub from_date: Option<Date>,
    pub to_date: Option<Date>,
    pub account_id: Option<Uuid>,
    pub fund_id: Option<Uuid>,
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TrialBalanceReportQuery {
    pub from_date: Option<Date>,
    pub to_date: Option<Date>,
    pub as_of_date: Option<Date>,
    pub fund_id: Option<Uuid>,
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BalanceSheetReportQuery {
    pub as_of_date: Option<Date>,
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CashFlowReportQuery {
    pub from_date: Option<Date>,
    pub to_date: Option<Date>,
    pub fund_id: Option<Uuid>,
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ArrearsReportQuery {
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
pub(crate) struct StudentBillsReportQuery {
    pub as_of_date: Option<Date>,
    pub academic_year_id: Option<Uuid>,
    pub fund_id: Option<Uuid>,
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SavingsRecapReportQuery {
    pub as_of_date: Option<Date>,
    pub search: Option<String>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
#[expect(
    clippy::struct_field_names,
    reason = "the names of the filters in the API"
)]
pub(crate) struct SavingsCardReportQuery {
    pub as_of_date: Option<Date>,
    pub from_date: Option<Date>,
    pub to_date: Option<Date>,
}

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ExportReportQuery {
    #[param(value_type = Option<ExportFormat>)]
    pub format: Option<String>,
    pub from_date: Option<Date>,
    pub to_date: Option<Date>,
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
