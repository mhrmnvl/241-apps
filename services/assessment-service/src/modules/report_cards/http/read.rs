use axum::Json;
use axum::extract::{Path, RawQuery, State};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::provisioning::ProvisioningToken;
use platform_core::response::ApiResponse;
use uuid::Uuid;

use super::query::{ReportCardQuery, parse_report_card_query};
use crate::modules::report_cards::dto::{
    MyLearningSummaryDto, ReportCardAverageDto, ReportCardDetailDto, ReportCardDto,
};
use crate::modules::report_cards::dtos_enrollment::{
    EnrollmentIdsRequest, ReportCardPaginatedResponse,
};
use crate::modules::report_cards::use_cases::{detail, my_learning, queries};
use crate::state::AssessmentState;

#[utoipa::path(
    post,
    path = "/report-cards/averages",
    tag = "Report Cards",
    request_body = EnrollmentIdsRequest,
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<Vec<ReportCardAverageDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_averages(
    _token: ProvisioningToken,
    State(state): State<AssessmentState>,
    Json(body): Json<EnrollmentIdsRequest>,
) -> Result<ApiResponse<Vec<ReportCardAverageDto>>, AppError> {
    Ok(ApiResponse::ok(
        queries::get_averages(&state, &body.enrollment_ids).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/student-report-cards",
    operation_id = "handle_list_report_cards",
    tag = "Report Cards",
    params(ReportCardQuery),
    responses(
        (status = 200, body = ReportCardPaginatedResponse),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    RawQuery(raw): RawQuery,
) -> Result<ReportCardPaginatedResponse, AppError> {
    assert_permissions(&user, &["report-cards.read"])?;
    let (filter, params) = parse_report_card_query(raw.as_deref())?.into_parts();
    let page = params.validated()?;
    let (data, total, summary) = queries::list_report_cards(&state, &filter, page).await?;
    Ok(ReportCardPaginatedResponse::new(
        data, total, page.page, page.limit, summary,
    ))
}

#[utoipa::path(
    get,
    path = "/student-report-cards/me",
    tag = "Report Cards",
    params(ReportCardQuery),
    responses(
        (status = 200, body = ReportCardPaginatedResponse),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_mine(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    RawQuery(raw): RawQuery,
) -> Result<ReportCardPaginatedResponse, AppError> {
    assert_permissions(&user, &["report-cards.read-own"])?;
    let (filter, params) = parse_report_card_query(raw.as_deref())?.into_parts();
    let page = params.validated()?;
    let (data, total, summary) = queries::list_my_report_cards(&state, &user, filter, page).await?;
    Ok(ReportCardPaginatedResponse::new(
        data, total, page.page, page.limit, summary,
    ))
}

#[utoipa::path(
    get,
    path = "/student-report-cards/me/learning-summary",
    tag = "Report Cards",
    responses(
        (status = 200, body = ApiResponse<MyLearningSummaryDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_my_learning_summary(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
) -> Result<ApiResponse<MyLearningSummaryDto>, AppError> {
    assert_permissions(&user, &["student-scores.read-own"])?;
    Ok(ApiResponse::ok(
        my_learning::get_my_learning_summary(&state, &user).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/student-report-cards/me/{id}/detail",
    tag = "Report Cards",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<ReportCardDetailDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_my_detail(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<ReportCardDetailDto>, AppError> {
    assert_permissions(&user, &["report-cards.read-own"])?;
    Ok(ApiResponse::ok(
        detail::get_my_detail(&state, &user, id).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/student-report-cards/{id}/detail",
    operation_id = "handle_report_card_detail",
    tag = "Report Cards",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<ReportCardDetailDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_detail(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<ReportCardDetailDto>, AppError> {
    assert_permissions(&user, &["report-cards.read"])?;
    Ok(ApiResponse::ok(detail::get_detail(&state, id).await?))
}

#[utoipa::path(
    get,
    path = "/student-report-cards/{id}",
    tag = "Report Cards",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<ReportCardDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_by_id(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<ReportCardDto>, AppError> {
    assert_permissions(&user, &["report-cards.read"])?;
    Ok(ApiResponse::ok(queries::get_by_id(&state, id).await?))
}
