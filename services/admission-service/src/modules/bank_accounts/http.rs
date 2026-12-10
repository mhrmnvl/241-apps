use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, patch};
use axum::{Json, Router};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use utoipa::OpenApi;
use uuid::Uuid;

use super::dto::{BankAccountDto, CreateBankAccountRequest, UpdateBankAccountRequest};
use super::use_cases;
use crate::state::AdmissionState;

#[derive(OpenApi)]
#[openapi(
    paths(
        handle_list_bank_accounts,
        handle_create_bank_account,
        handle_update_bank_account,
        handle_delete_bank_account
    ),
    components(schemas(BankAccountDto, CreateBankAccountRequest, UpdateBankAccountRequest))
)]
pub(crate) struct BankAccountsApi;

pub(super) fn router() -> Router<AdmissionState> {
    Router::new()
        .route(
            "/admissions/bank-accounts",
            get(handle_list_bank_accounts).post(handle_create_bank_account),
        )
        .route(
            "/admissions/bank-accounts/{id}",
            patch(handle_update_bank_account).delete(handle_delete_bank_account),
        )
}

#[utoipa::path(
    get,
    path = "/admissions/bank-accounts",
    tag = "Admission — Bank accounts",
    security(("bearerAuth" = [])),
    responses(
        (status = 200, body = ApiResponse<Vec<BankAccountDto>>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_bank_accounts(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
) -> Result<ApiResponse<Vec<BankAccountDto>>, AppError> {
    assert_permissions(&user, &["admission-bank-accounts.read"])?;
    Ok(ApiResponse::ok(use_cases::list(&state).await?))
}

#[utoipa::path(
    post,
    path = "/admissions/bank-accounts",
    tag = "Admission — Bank accounts",
    request_body = CreateBankAccountRequest,
    security(("bearerAuth" = [])),
    responses(
        (status = 201, body = ApiResponse<BankAccountDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_bank_account(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Json(body): Json<CreateBankAccountRequest>,
) -> Result<ApiResponse<BankAccountDto>, AppError> {
    assert_permissions(&user, &["admission-bank-accounts.create"])?;
    let actor_id = user.user_uuid()?;
    Ok(ApiResponse::created(
        use_cases::create(&state, actor_id, body).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/admissions/bank-accounts/{id}",
    tag = "Admission — Bank accounts",
    params(("id" = Uuid, Path, description = "Bank account ID")),
    request_body = UpdateBankAccountRequest,
    security(("bearerAuth" = [])),
    responses(
        (status = 200, body = ApiResponse<BankAccountDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_bank_account(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateBankAccountRequest>,
) -> Result<ApiResponse<BankAccountDto>, AppError> {
    assert_permissions(&user, &["admission-bank-accounts.update"])?;
    let actor_id = user.user_uuid()?;
    Ok(ApiResponse::ok(
        use_cases::update(&state, actor_id, id, body).await?,
    ))
}

#[utoipa::path(
    delete,
    path = "/admissions/bank-accounts/{id}",
    tag = "Admission — Bank accounts",
    params(("id" = Uuid, Path, description = "Bank account ID")),
    security(("bearerAuth" = [])),
    responses(
        (status = 204, description = "Bank account deleted"),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_bank_account(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["admission-bank-accounts.delete"])?;
    let actor_id = user.user_uuid()?;
    use_cases::delete(&state, actor_id, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
