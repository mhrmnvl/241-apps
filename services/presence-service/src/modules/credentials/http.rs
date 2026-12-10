use axum::extract::{Path, Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::pagination::PaginationParams;
use platform_core::response::{ApiResponse, PaginatedResponse};
use serde::Deserialize;
use utoipa::IntoParams;
use uuid::Uuid;

use super::domain::{
    CredentialDto, CredentialStatus, CredentialStatusDto, CredentialWithCodeDto,
    IssueCredentialInput, ListCredentialsFilter, PresenceSubjectType, ReplaceCredentialInput,
    RevokeCredentialInput,
};
use super::use_cases;
use crate::state::PresenceState;

#[derive(Debug, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListCredentialsQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub subject_type: Option<PresenceSubjectType>,
    pub status: Option<CredentialStatus>,
    pub user_id: Option<Uuid>,
    pub search: Option<String>,
}

pub(super) fn router() -> Router<PresenceState> {
    Router::new()
        .route("/presence/credentials", post(handle_issue_credential))
        .route("/presence/credentials/print", get(handle_print_credentials))
        .route("/presence/credentials/{id}", get(handle_get_credential))
        .route(
            "/presence/credentials/{id}/revoke",
            post(handle_revoke_credential),
        )
        .route(
            "/presence/credentials/{id}/replace",
            post(handle_replace_credential),
        )
}

pub(super) fn bulk_router() -> Router<PresenceState> {
    Router::new().route("/presence/credentials", get(handle_list_credentials))
}

#[utoipa::path(
    get, path = "/presence/credentials", tag = "Credentials", params(ListCredentialsQuery),
    responses(
        (status = 200, body = PaginatedResponse<CredentialDto>),
        (status = 401, body = ErrorEnvelope), (status = 403, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_credentials(
    user: AuthenticatedUser,
    State(state): State<PresenceState>,
    Query(query): Query<ListCredentialsQuery>,
) -> Result<PaginatedResponse<CredentialDto>, AppError> {
    assert_permissions(&user, &["presence-credentials.read"])?;
    let page = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .normalize();
    let filter = ListCredentialsFilter {
        subject_type: query.subject_type,
        status: query.status,
        user_id: query.user_id,
        search: query.search,
    };
    let res = use_cases::read::list(&state, &filter, page).await?;
    Ok(PaginatedResponse::new(
        res.items, res.total, page.page, page.limit,
    ))
}

#[utoipa::path(
    get, path = "/presence/credentials/print", tag = "Credentials",
    params(("userIds" = String, Query, description = "Daftar UUID pengguna dipisah koma atau parameter berulang (1..=200)")),
    responses(
        (status = 200, body = ApiResponse<Vec<CredentialWithCodeDto>>),
        (status = 400, body = ErrorEnvelope), (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope), (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_print_credentials(
    user: AuthenticatedUser,
    State(state): State<PresenceState>,
    Query(query_pairs): Query<Vec<(String, String)>>,
) -> Result<ApiResponse<Vec<CredentialWithCodeDto>>, AppError> {
    assert_permissions(&user, &["presence-credentials.read"])?;
    Ok(ApiResponse::ok(
        use_cases::read::print(&state, &query_pairs).await?,
    ))
}

#[utoipa::path(
    get, path = "/presence/credentials/{id}", tag = "Credentials", params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<CredentialDto>),
        (status = 401, body = ErrorEnvelope), (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope), (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_credential(
    user: AuthenticatedUser,
    State(state): State<PresenceState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<CredentialDto>, AppError> {
    assert_permissions(&user, &["presence-credentials.read"])?;
    Ok(ApiResponse::ok(use_cases::read::get(&state, id).await?))
}

#[utoipa::path(
    post, path = "/presence/credentials", tag = "Credentials", request_body = IssueCredentialInput,
    responses(
        (status = 201, body = ApiResponse<CredentialWithCodeDto>),
        (status = 400, body = ErrorEnvelope), (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope), (status = 409, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_issue_credential(
    user: AuthenticatedUser,
    State(state): State<PresenceState>,
    Json(input): Json<IssueCredentialInput>,
) -> Result<ApiResponse<CredentialWithCodeDto>, AppError> {
    assert_permissions(&user, &["presence-credentials.create"])?;
    let actor_id = user.user_uuid()?;
    Ok(ApiResponse::created(
        use_cases::issue::execute(&state, actor_id, input).await?,
    ))
}

#[utoipa::path(
    post, path = "/presence/credentials/{id}/revoke", tag = "Credentials",
    params(("id" = Uuid, Path)), request_body = RevokeCredentialInput,
    responses(
        (status = 201, body = ApiResponse<CredentialStatusDto>),
        (status = 400, body = ErrorEnvelope), (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope), (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_revoke_credential(
    user: AuthenticatedUser,
    State(state): State<PresenceState>,
    Path(id): Path<Uuid>,
    Json(input): Json<RevokeCredentialInput>,
) -> Result<ApiResponse<CredentialStatusDto>, AppError> {
    assert_permissions(&user, &["presence-credentials.update"])?;
    Ok(ApiResponse::created(
        use_cases::revoke::execute(&state, id, input).await?,
    ))
}

#[utoipa::path(
    post, path = "/presence/credentials/{id}/replace", tag = "Credentials",
    params(("id" = Uuid, Path)), request_body = ReplaceCredentialInput,
    responses(
        (status = 201, body = ApiResponse<CredentialWithCodeDto>),
        (status = 400, body = ErrorEnvelope), (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope), (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope), (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_replace_credential(
    user: AuthenticatedUser,
    State(state): State<PresenceState>,
    Path(id): Path<Uuid>,
    Json(input): Json<ReplaceCredentialInput>,
) -> Result<ApiResponse<CredentialWithCodeDto>, AppError> {
    assert_permissions(&user, &["presence-credentials.create"])?;
    let actor_id = user.user_uuid()?;
    Ok(ApiResponse::created(
        use_cases::replace::execute(&state, actor_id, id, input).await?,
    ))
}
