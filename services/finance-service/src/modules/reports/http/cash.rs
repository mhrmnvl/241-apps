use axum::Router;
use axum::extract::{Query, State};
use axum::routing::get;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;

use crate::modules::reports::dto::{
    CashFlowReportQuery, CashFlowReportResponseDto, CashbookReportQuery, CashbookReportResponseDto,
    FundCashbookReportQuery, FundCashbookReportResponseDto,
};
use crate::modules::reports::use_cases::cash_flow::{self, GetCashFlowInput};
use crate::modules::reports::use_cases::cashbook::{self, GetCashbookInput};
use crate::modules::reports::use_cases::fund_cashbook::{self, GetFundCashbookInput};
use crate::state::FinanceState;

pub(super) fn router() -> Router<FinanceState> {
    Router::new()
        .route("/finance-reports/cashbook", get(handle_get_cashbook))
        .route(
            "/finance-reports/fund-cashbook",
            get(handle_get_fund_cashbook),
        )
        .route("/finance-reports/cash-flow", get(handle_get_cash_flow))
}

#[utoipa::path(
    get,
    path = "/finance-reports/cashbook",
    tag = "Finance Reports",
    params(CashbookReportQuery),
    responses(
        (status = 200, body = ApiResponse<CashbookReportResponseDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_cashbook(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Query(query): Query<CashbookReportQuery>,
) -> Result<ApiResponse<CashbookReportResponseDto>, AppError> {
    assert_permissions(&user, &["finance-reports.read"])?;
    let report = cashbook::execute(
        &state,
        GetCashbookInput {
            date_from: query.date_from,
            date_to: query.date_to,
            cash_account_id: query.cash_account_id,
            fund_id: query.fund_id,
        },
    )
    .await?;
    Ok(ApiResponse::ok(CashbookReportResponseDto::from(report)))
}

#[utoipa::path(
    get,
    path = "/finance-reports/fund-cashbook",
    tag = "Finance Reports",
    params(FundCashbookReportQuery),
    responses(
        (status = 200, body = ApiResponse<FundCashbookReportResponseDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_fund_cashbook(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Query(query): Query<FundCashbookReportQuery>,
) -> Result<ApiResponse<FundCashbookReportResponseDto>, AppError> {
    assert_permissions(&user, &["finance-reports.read"])?;
    let report = fund_cashbook::execute(
        &state,
        GetFundCashbookInput {
            date_from: query.date_from,
            date_to: query.date_to,
            fund_id: query.fund_id,
        },
    )
    .await?;
    Ok(ApiResponse::ok(FundCashbookReportResponseDto::from(report)))
}

#[utoipa::path(
    get,
    path = "/finance-reports/cash-flow",
    tag = "Finance Reports",
    params(CashFlowReportQuery),
    responses(
        (status = 200, body = ApiResponse<CashFlowReportResponseDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_cash_flow(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Query(query): Query<CashFlowReportQuery>,
) -> Result<ApiResponse<CashFlowReportResponseDto>, AppError> {
    assert_permissions(&user, &["finance-reports.read"])?;
    let report = cash_flow::execute(
        &state,
        GetCashFlowInput {
            date_from: query.date_from,
            date_to: query.date_to,
            fund_id: query.fund_id,
        },
    )
    .await?;
    Ok(ApiResponse::ok(CashFlowReportResponseDto::from(report)))
}
