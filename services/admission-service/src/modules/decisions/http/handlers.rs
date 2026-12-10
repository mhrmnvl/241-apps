use axum::Json;
use axum::extract::{Path, Query, State};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::decisions::domain::{
    AcceptDecisionRequest, AcceptManyRequest, AcceptManyResponseDto, CancelDecisionRequest,
    DecisionMetaDto, DecisionOutcomeDto, DecisionQueueQuery, DecisionRowDto, RejectDecisionRequest,
};
use crate::modules::decisions::use_cases;
use crate::shared::response::QueueResponse;
use crate::state::AdmissionState;

#[utoipa::path(
    get,
    path = "/admissions/decisions",
    operation_id = "handle_get_decisions_queue",
    tag = "Admission — Decisions",
    params(DecisionQueueQuery),
    security(("bearerAuth" = [])),
    responses(
        (status = 200, body = QueueResponse<DecisionRowDto, DecisionMetaDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_queue(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Query(query): Query<DecisionQueueQuery>,
) -> Result<QueueResponse<DecisionRowDto, DecisionMetaDto>, AppError> {
    assert_permissions(&user, &["admission-decisions.read"])?;
    use_cases::get_queue(&state, query).await
}

#[utoipa::path(
    post,
    path = "/admissions/decisions/accept-many",
    tag = "Admission — Decisions",
    request_body = AcceptManyRequest,
    security(("bearerAuth" = [])),
    responses(
        (status = 201, body = ApiResponse<AcceptManyResponseDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_accept_many(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Json(body): Json<AcceptManyRequest>,
) -> Result<ApiResponse<AcceptManyResponseDto>, AppError> {
    assert_permissions(&user, &["admission-decisions.decide"])?;
    let admin_id = user.user_uuid()?;
    Ok(ApiResponse::created(
        use_cases::accept_many(&state, admin_id, body).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/admissions/decisions/{applicationId}/accept",
    tag = "Admission — Decisions",
    params(("applicationId" = Uuid, Path, description = "Application ID")),
    request_body = AcceptDecisionRequest,
    security(("bearerAuth" = [])),
    responses(
        (status = 201, body = ApiResponse<DecisionOutcomeDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_accept(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Path(application_id): Path<Uuid>,
    body: Option<Json<AcceptDecisionRequest>>,
) -> Result<ApiResponse<DecisionOutcomeDto>, AppError> {
    assert_permissions(&user, &["admission-decisions.decide"])?;
    let admin_id = user.user_uuid()?;
    let req = body.map(|Json(b)| b).unwrap_or_default();
    Ok(ApiResponse::created(
        use_cases::accept_one(&state, application_id, admin_id, req).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/admissions/decisions/{applicationId}/reject",
    tag = "Admission — Decisions",
    params(("applicationId" = Uuid, Path, description = "Application ID")),
    request_body = RejectDecisionRequest,
    security(("bearerAuth" = [])),
    responses(
        (status = 201, body = ApiResponse<DecisionOutcomeDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_reject(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Path(application_id): Path<Uuid>,
    Json(body): Json<RejectDecisionRequest>,
) -> Result<ApiResponse<DecisionOutcomeDto>, AppError> {
    assert_permissions(&user, &["admission-decisions.decide"])?;
    let admin_id = user.user_uuid()?;
    Ok(ApiResponse::created(
        use_cases::reject_one(&state, application_id, admin_id, body).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/admissions/decisions/{applicationId}/cancel-acceptance",
    tag = "Admission — Decisions",
    params(("applicationId" = Uuid, Path, description = "Application ID")),
    request_body = CancelDecisionRequest,
    security(("bearerAuth" = [])),
    responses(
        (status = 201, body = ApiResponse<DecisionOutcomeDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_cancel_acceptance(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Path(application_id): Path<Uuid>,
    Json(body): Json<CancelDecisionRequest>,
) -> Result<ApiResponse<DecisionOutcomeDto>, AppError> {
    assert_permissions(&user, &["admission-decisions.decide"])?;
    let admin_id = user.user_uuid()?;
    Ok(ApiResponse::created(
        use_cases::cancel_acceptance(&state, application_id, admin_id, body).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/admissions/decisions/{applicationId}/cancel-rejection",
    tag = "Admission — Decisions",
    params(("applicationId" = Uuid, Path, description = "Application ID")),
    request_body = CancelDecisionRequest,
    security(("bearerAuth" = [])),
    responses(
        (status = 201, body = ApiResponse<DecisionOutcomeDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_cancel_rejection(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Path(application_id): Path<Uuid>,
    Json(body): Json<CancelDecisionRequest>,
) -> Result<ApiResponse<DecisionOutcomeDto>, AppError> {
    assert_permissions(&user, &["admission-decisions.decide"])?;
    let admin_id = user.user_uuid()?;
    Ok(ApiResponse::created(
        use_cases::cancel_rejection(&state, application_id, admin_id, body).await?,
    ))
}
