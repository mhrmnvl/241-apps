use axum::Router;
use axum::extract::{Path, State};
use axum::response::Response;
use axum::routing::get;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::budgets::dto::BudgetRealizationDto;
use crate::modules::budgets::use_cases;
use crate::shared::excel::XLSX_CONTENT_TYPE;
use crate::shared::http_headers::attachment_response;
use crate::state::FinanceState;

pub(super) fn router() -> Router<FinanceState> {
    Router::new().route(
        "/finance-budgets/{id}/realization",
        get(handle_get_budget_realization),
    )
}

pub(super) fn bulk_router() -> Router<FinanceState> {
    Router::new().route(
        "/finance-budgets/{id}/realization/export",
        get(handle_export_budget_realization),
    )
}

#[utoipa::path(
    get,
    path = "/finance-budgets/{id}/realization",
    tag = "Finance Budgets",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<BudgetRealizationDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_budget_realization(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<BudgetRealizationDto>, AppError> {
    assert_permissions(&user, &["finance-budgets.read"])?;
    let realization = use_cases::realization::execute(&state, id).await?;
    Ok(ApiResponse::ok(realization))
}

#[utoipa::path(
    get,
    path = "/finance-budgets/{id}/realization/export",
    tag = "Finance Budgets",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, description = "Excel RAPBM realization workbook bytes", content_type = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_export_budget_realization(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Path(id): Path<Uuid>,
) -> Result<Response, AppError> {
    assert_permissions(&user, &["finance-budgets.read", "finance-reports.export"])?;
    let export = use_cases::export_realization::execute(&state, id).await?;
    Ok(attachment_response(
        export.bytes,
        XLSX_CONTENT_TYPE,
        &export.filename,
    ))
}
