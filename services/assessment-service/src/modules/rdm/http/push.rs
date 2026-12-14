use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use uuid::Uuid;

use super::super::dtos_push::{
    PushRdmAllRequest, PushRdmRequest, RdmAccountResponseDto, RdmPushBatchResponseDto,
    RdmPushResponseDto, RdmPushStatusQuery, RdmPushStatusRowDto, SaveRdmAccountRequest,
};
use super::super::use_cases::list_rdm_push_status::list_status;
use super::super::use_cases::push_rdm::{ActingAs, PushRdmInput, push_rdm};
use super::super::use_cases::push_rdm_all::start_push_all;
use super::super::use_cases::rdm_account::{SaveAccountError, get_account, save_account};
use crate::state::AssessmentState;

pub(super) enum RdmAccountHttpError {
    App(AppError),
    BadGateway(String),
}

impl From<AppError> for RdmAccountHttpError {
    fn from(value: AppError) -> Self {
        Self::App(value)
    }
}

impl From<SaveAccountError> for RdmAccountHttpError {
    fn from(value: SaveAccountError) -> Self {
        match value {
            SaveAccountError::App(err) => Self::App(err),
            SaveAccountError::BadGateway(msg) => Self::BadGateway(msg),
        }
    }
}

impl IntoResponse for RdmAccountHttpError {
    fn into_response(self) -> Response {
        match self {
            Self::App(err) => err.into_response(),
            Self::BadGateway(message) => (
                StatusCode::BAD_GATEWAY,
                Json(ErrorEnvelope {
                    status_code: StatusCode::BAD_GATEWAY.as_u16(),
                    code: None,
                    message,
                    error: Some("Bad Gateway".to_owned()),
                    data: None,
                }),
            )
                .into_response(),
        }
    }
}

#[utoipa::path(
    get,
    path = "/assessment-items/rdm/account",
    tag = "RDM",
    responses(
        (status = 200, body = ApiResponse<RdmAccountResponseDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(super) async fn handle_get_rdm_account(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
) -> Result<ApiResponse<RdmAccountResponseDto>, AppError> {
    assert_permissions(&user, &["assessment-items.rdm"])?;
    Ok(ApiResponse::ok(
        get_account(&state, user.user_uuid()?).await?,
    ))
}

#[utoipa::path(
    put,
    path = "/assessment-items/rdm/account",
    tag = "RDM",
    request_body = SaveRdmAccountRequest,
    responses(
        (status = 200, body = ApiResponse<RdmAccountResponseDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 502, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(super) async fn handle_save_rdm_account(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Json(body): Json<SaveRdmAccountRequest>,
) -> Result<ApiResponse<RdmAccountResponseDto>, RdmAccountHttpError> {
    assert_permissions(&user, &["assessment-items.rdm"])?;
    let user_id = user.user_uuid()?;
    Ok(ApiResponse::ok(save_account(&state, user_id, body).await?))
}

#[utoipa::path(
    get,
    path = "/assessment-items/rdm/push-status",
    tag = "RDM",
    params(RdmPushStatusQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<RdmPushStatusRowDto>>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(super) async fn handle_list_rdm_push_status(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Query(query): Query<RdmPushStatusQuery>,
) -> Result<ApiResponse<Vec<RdmPushStatusRowDto>>, AppError> {
    assert_permissions(&user, &["assessment-items.rdm-push-all"])?;
    Ok(ApiResponse::ok(
        list_status(&state, query.semester_id).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/assessment-items/rdm/push-all",
    tag = "RDM",
    request_body = PushRdmAllRequest,
    responses(
        (status = 202, body = ApiResponse<RdmPushBatchResponseDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(super) async fn handle_push_rdm_all(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Json(body): Json<PushRdmAllRequest>,
) -> Result<ApiResponse<RdmPushBatchResponseDto>, AppError> {
    assert_permissions(&user, &["assessment-items.rdm-push-all"])?;
    let batch_id = start_push_all(
        &state,
        user.user_uuid()?,
        body.semester_id,
        body.confirm_resend,
    )?;
    Ok(ApiResponse {
        status_code: StatusCode::ACCEPTED.as_u16(),
        message: "Success".to_owned(),
        data: RdmPushBatchResponseDto { batch_id },
    })
}

#[utoipa::path(
    post,
    path = "/assessment-items/rdm/push/{teachingAssignmentId}",
    tag = "RDM",
    params(
        ("teachingAssignmentId" = Uuid, Path, description = "Teaching assignment ID")
    ),
    request_body = PushRdmRequest,
    responses(
        (status = 200, body = ApiResponse<RdmPushResponseDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(super) async fn handle_push_rdm(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Path(teaching_assignment_id): Path<Uuid>,
    Json(body): Json<PushRdmRequest>,
) -> Result<ApiResponse<RdmPushResponseDto>, AppError> {
    assert_permissions(&user, &["assessment-items.rdm"])?;
    let res = push_rdm(
        &state,
        PushRdmInput {
            user_id: user.user_uuid()?,
            teaching_assignment_id,
            confirm_resend: body.confirm_resend,
            acting_as: ActingAs::Teacher,
            batch_id: None,
        },
    )
    .await?;
    Ok(ApiResponse::ok(res))
}
