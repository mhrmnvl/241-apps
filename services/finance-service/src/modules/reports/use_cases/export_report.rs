use chrono::NaiveDate;
use platform_core::error::AppError;
use uuid::Uuid;

use super::export_payload::load_payload;
use crate::modules::reports::domain::{
    build_export_filename, parse_export_format, parse_report_type,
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
