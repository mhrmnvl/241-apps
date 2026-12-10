use axum::Router;
use axum::extract::{Path, Query, State};
use axum::response::Response;
use axum::routing::get;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};

use crate::modules::reports::domain::ReportType;
use crate::modules::reports::dto::ExportReportQuery;
use crate::modules::reports::use_cases::export_report::{self, ExportReportInput};
use crate::shared::excel::XLSX_CONTENT_TYPE;
use crate::shared::http_headers::attachment_response;
use crate::state::FinanceState;

pub(super) fn bulk_router() -> Router<FinanceState> {
    Router::new().route(
        "/finance-reports/{reportType}/export",
        get(handle_export_report),
    )
}

#[utoipa::path(
    get,
    path = "/finance-reports/{reportType}/export",
    tag = "Finance Reports",
    params(("reportType" = ReportType, Path), ExportReportQuery),
    responses(
        (status = 200, description = "Excel report workbook bytes", content_type = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_export_report(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Path(report_type): Path<String>,
    Query(query): Query<ExportReportQuery>,
) -> Result<Response, AppError> {
    assert_permissions(&user, &["finance-reports.export"])?;
    let export = export_report::execute(
        &state,
        ExportReportInput {
            report_type,
            format: query.format,
            from_date: query.from_date,
            to_date: query.to_date,
            as_of_date: query.as_of_date,
            cash_account_id: query.cash_account_id,
            fund_id: query.fund_id,
            account_id: query.account_id,
            payer_kind: query.payer_kind,
            student_status: query.student_status,
            academic_year_id: query.academic_year_id,
            semester_id: query.semester_id,
            overdue_only: query.overdue_only.unwrap_or(false),
            search: query.search,
            is_active: query.is_active,
        },
    )
    .await?;
    Ok(attachment_response(
        export.bytes,
        XLSX_CONTENT_TYPE,
        &export.filename,
    ))
}
