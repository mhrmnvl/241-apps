use axum::Router;
use axum::extract::{Path, Query, State};
use axum::routing::get;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::reports::dto::{
    ArrearsReportQuery, ArrearsReportResponseDto, SavingsCardReportQuery,
    SavingsCardReportResponseDto, SavingsRecapReportQuery, SavingsRecapReportResponseDto,
    StudentBillsReportQuery, StudentBillsReportResponseDto,
};
use crate::modules::reports::use_cases::arrears::{self, GetArrearsInput};
use crate::modules::reports::use_cases::savings_card::{self, GetSavingsCardInput};
use crate::modules::reports::use_cases::savings_recap::{self, GetSavingsRecapInput};
use crate::modules::reports::use_cases::student_bills::{self, GetStudentBillsInput};
use crate::state::FinanceState;

pub(super) fn router() -> Router<FinanceState> {
    Router::new()
        .route("/finance-reports/arrears", get(handle_get_arrears))
        .route(
            "/finance-reports/student-bills/{userId}",
            get(handle_get_student_bills),
        )
        .route(
            "/finance-reports/savings-recap",
            get(handle_get_savings_recap),
        )
        .route(
            "/finance-reports/savings-card/{userId}",
            get(handle_get_savings_card),
        )
}

#[utoipa::path(
    get,
    path = "/finance-reports/arrears",
    tag = "Finance Reports",
    params(ArrearsReportQuery),
    responses(
        (status = 200, body = ApiResponse<ArrearsReportResponseDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_arrears(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Query(query): Query<ArrearsReportQuery>,
) -> Result<ApiResponse<ArrearsReportResponseDto>, AppError> {
    assert_permissions(&user, &["finance-reports.read"])?;
    let report = arrears::execute(
        &state,
        GetArrearsInput {
            as_of_date: query.as_of_date,
            payer_kind: query.payer_kind,
            student_status: query.student_status,
            fund_id: query.fund_id,
            academic_year_id: query.academic_year_id,
            semester_id: query.semester_id,
            overdue_only: query.overdue_only.unwrap_or(false),
            search: query.search,
        },
    )
    .await?;
    Ok(ApiResponse::ok(ArrearsReportResponseDto::from(report)))
}

#[utoipa::path(
    get,
    path = "/finance-reports/student-bills/{userId}",
    tag = "Finance Reports",
    params(("userId" = Uuid, Path), StudentBillsReportQuery),
    responses(
        (status = 200, body = ApiResponse<StudentBillsReportResponseDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_student_bills(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Path(user_id): Path<Uuid>,
    Query(query): Query<StudentBillsReportQuery>,
) -> Result<ApiResponse<StudentBillsReportResponseDto>, AppError> {
    assert_permissions(&user, &["finance-reports.read"])?;
    let report = student_bills::execute(
        &state,
        GetStudentBillsInput {
            user_id,
            as_of_date: query.as_of_date,
            academic_year_id: query.academic_year_id,
            fund_id: query.fund_id,
        },
    )
    .await?;
    Ok(ApiResponse::ok(StudentBillsReportResponseDto::from(report)))
}

#[utoipa::path(
    get,
    path = "/finance-reports/savings-recap",
    tag = "Finance Reports",
    params(SavingsRecapReportQuery),
    responses(
        (status = 200, body = ApiResponse<SavingsRecapReportResponseDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_savings_recap(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Query(query): Query<SavingsRecapReportQuery>,
) -> Result<ApiResponse<SavingsRecapReportResponseDto>, AppError> {
    assert_permissions(&user, &["finance-reports.read"])?;
    let report = savings_recap::execute(
        &state,
        GetSavingsRecapInput {
            as_of_date: query.as_of_date,
            search: query.search,
            is_active: query.is_active,
        },
    )
    .await?;
    Ok(ApiResponse::ok(SavingsRecapReportResponseDto::from(report)))
}

#[utoipa::path(
    get,
    path = "/finance-reports/savings-card/{userId}",
    tag = "Finance Reports",
    params(("userId" = Uuid, Path), SavingsCardReportQuery),
    responses(
        (status = 200, body = ApiResponse<SavingsCardReportResponseDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_savings_card(
    user: AuthenticatedUser,
    State(state): State<FinanceState>,
    Path(user_id): Path<Uuid>,
    Query(query): Query<SavingsCardReportQuery>,
) -> Result<ApiResponse<SavingsCardReportResponseDto>, AppError> {
    assert_permissions(&user, &["finance-reports.read"])?;
    let report = savings_card::execute(
        &state,
        GetSavingsCardInput {
            user_id,
            as_of_date: query.as_of_date,
            from_date: query.from_date,
            to_date: query.to_date,
        },
    )
    .await?;
    Ok(ApiResponse::ok(SavingsCardReportResponseDto::from(report)))
}
