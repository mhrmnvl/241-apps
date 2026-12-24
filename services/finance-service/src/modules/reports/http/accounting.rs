use axum::Router;
use axum::extract::{Query, State};
use axum::routing::get;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;

use crate::modules::reports::dto::{
    ActivityReportQuery, ActivityReportResponseDto, BalanceSheetReportQuery,
    BalanceSheetReportResponseDto, GeneralLedgerReportQuery, GeneralLedgerReportResponseDto,
    TrialBalanceReportQuery, TrialBalanceReportResponseDto,
};
use crate::modules::reports::use_cases::activity::{self, GetActivityInput};
use crate::modules::reports::use_cases::balance_sheet::{self, GetBalanceSheetInput};
use crate::modules::reports::use_cases::general_ledger::{self, GetGeneralLedgerInput};
use crate::modules::reports::use_cases::trial_balance::{self, GetTrialBalanceInput};
use crate::state::FinanceState;

pub(super) fn router() -> Router<FinanceState> {
    Router::new()
        .route(
            "/finance-reports/general-ledger",
            get(handle_get_general_ledger),
        )
        .route(
            "/finance-reports/trial-balance",
            get(handle_get_trial_balance),
        )
        .route("/finance-reports/activity", get(handle_get_activity))
        .route(
            "/finance-reports/balance-sheet",
            get(handle_get_balance_sheet),
        )
}

#[utoipa::path(
    get,
    path = "/finance-reports/general-ledger",
    tag = "Finance Reports",
    params(GeneralLedgerReportQuery),
    responses(
        (status = 200, body = ApiResponse<GeneralLedgerReportResponseDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_general_ledger(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Query(query): Query<GeneralLedgerReportQuery>,
) -> Result<ApiResponse<GeneralLedgerReportResponseDto>, AppError> {
    assert_permissions(&user, &["finance-reports.read"])?;
    let report = general_ledger::execute(
        &state,
        GetGeneralLedgerInput {
            date_from: query.date_from,
            date_to: query.date_to,
            account_id: query.account_id,
            fund_id: query.fund_id,
        },
    )
    .await?;
    Ok(ApiResponse::ok(GeneralLedgerReportResponseDto::from(
        report,
    )))
}

#[utoipa::path(
    get,
    path = "/finance-reports/trial-balance",
    tag = "Finance Reports",
    params(TrialBalanceReportQuery),
    responses(
        (status = 200, body = ApiResponse<TrialBalanceReportResponseDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_trial_balance(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Query(query): Query<TrialBalanceReportQuery>,
) -> Result<ApiResponse<TrialBalanceReportResponseDto>, AppError> {
    assert_permissions(&user, &["finance-reports.read"])?;
    let report = trial_balance::execute(
        &state,
        GetTrialBalanceInput {
            date_from: query.date_from,
            date_to: query.date_to,
            as_of_date: query.as_of_date,
            fund_id: query.fund_id,
        },
    )
    .await?;
    Ok(ApiResponse::ok(TrialBalanceReportResponseDto::from(report)))
}

#[utoipa::path(
    get,
    path = "/finance-reports/activity",
    tag = "Finance Reports",
    params(ActivityReportQuery),
    responses(
        (status = 200, body = ApiResponse<ActivityReportResponseDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_activity(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Query(query): Query<ActivityReportQuery>,
) -> Result<ApiResponse<ActivityReportResponseDto>, AppError> {
    assert_permissions(&user, &["finance-reports.read"])?;
    let report = activity::execute(
        &state,
        GetActivityInput {
            date_from: query.date_from,
            date_to: query.date_to,
        },
    )
    .await?;
    Ok(ApiResponse::ok(ActivityReportResponseDto::from(report)))
}

#[utoipa::path(
    get,
    path = "/finance-reports/balance-sheet",
    tag = "Finance Reports",
    params(BalanceSheetReportQuery),
    responses(
        (status = 200, body = ApiResponse<BalanceSheetReportResponseDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_balance_sheet(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Query(query): Query<BalanceSheetReportQuery>,
) -> Result<ApiResponse<BalanceSheetReportResponseDto>, AppError> {
    assert_permissions(&user, &["finance-reports.read"])?;
    let report = balance_sheet::execute(
        &state,
        GetBalanceSheetInput {
            as_of_date: query.as_of_date,
        },
    )
    .await?;
    Ok(ApiResponse::ok(BalanceSheetReportResponseDto::from(report)))
}
