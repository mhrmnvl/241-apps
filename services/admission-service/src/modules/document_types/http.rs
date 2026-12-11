use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{delete, get, patch, put};
use axum::{Json, Router};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use utoipa::OpenApi;
use uuid::Uuid;

use super::dto::{
    CreateDocumentTypeRequest, DocumentTypeDto, ReorderDocumentTypesRequest,
    UpdateDocumentTypeRequest,
};
use super::use_cases;
use crate::state::AdmissionState;

#[derive(OpenApi)]
#[openapi(
    paths(
        handle_list_document_types,
        handle_create_document_type,
        handle_reorder_document_types,
        handle_update_document_type,
        handle_delete_document_type
    ),
    components(schemas(
        DocumentTypeDto,
        CreateDocumentTypeRequest,
        UpdateDocumentTypeRequest,
        ReorderDocumentTypesRequest
    ))
)]
pub(crate) struct DocumentTypesApi;

pub(super) fn router() -> Router<AdmissionState> {
    Router::new()
        .route(
            "/admissions/document-types",
            get(handle_list_document_types).post(handle_create_document_type),
        )
        .route(
            "/admissions/document-types/order",
            put(handle_reorder_document_types),
        )
        .route(
            "/admissions/document-types/{id}",
            delete(handle_delete_document_type),
        )
}

pub(super) fn bulk_router() -> Router<AdmissionState> {
    Router::new().route(
        "/admissions/document-types/{id}",
        patch(handle_update_document_type),
    )
}

#[utoipa::path(
    get,
    path = "/admissions/document-types",
    tag = "Admission — Document types",
    security(("bearerAuth" = [])),
    responses(
        (status = 200, body = ApiResponse<Vec<DocumentTypeDto>>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_document_types(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
) -> Result<ApiResponse<Vec<DocumentTypeDto>>, AppError> {
    assert_permissions(&user, &["admission-document-types.read"])?;
    Ok(ApiResponse::ok(use_cases::list::execute(&state).await?))
}

#[utoipa::path(
    post,
    path = "/admissions/document-types",
    tag = "Admission — Document types",
    request_body = CreateDocumentTypeRequest,
    security(("bearerAuth" = [])),
    responses(
        (status = 201, body = ApiResponse<DocumentTypeDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_document_type(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Json(body): Json<CreateDocumentTypeRequest>,
) -> Result<ApiResponse<DocumentTypeDto>, AppError> {
    assert_permissions(&user, &["admission-document-types.create"])?;
    let actor_id = user.user_uuid()?;
    Ok(ApiResponse::created(
        use_cases::create::execute(&state, actor_id, body).await?,
    ))
}

#[utoipa::path(
    put,
    path = "/admissions/document-types/order",
    tag = "Admission — Document types",
    request_body = ReorderDocumentTypesRequest,
    security(("bearerAuth" = [])),
    responses(
        (status = 200, body = ApiResponse<Vec<DocumentTypeDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_reorder_document_types(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Json(body): Json<ReorderDocumentTypesRequest>,
) -> Result<ApiResponse<Vec<DocumentTypeDto>>, AppError> {
    assert_permissions(&user, &["admission-document-types.update"])?;
    let actor_id = user.user_uuid()?;
    Ok(ApiResponse::ok(
        use_cases::reorder::execute(&state, actor_id, body).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/admissions/document-types/{id}",
    tag = "Admission — Document types",
    params(("id" = Uuid, Path, description = "Document type ID")),
    request_body = UpdateDocumentTypeRequest,
    security(("bearerAuth" = [])),
    responses(
        (status = 200, body = ApiResponse<DocumentTypeDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_document_type(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateDocumentTypeRequest>,
) -> Result<ApiResponse<DocumentTypeDto>, AppError> {
    assert_permissions(&user, &["admission-document-types.update"])?;
    let actor_id = user.user_uuid()?;
    Ok(ApiResponse::ok(
        use_cases::update::execute(&state, actor_id, id, body).await?,
    ))
}

#[utoipa::path(
    delete,
    path = "/admissions/document-types/{id}",
    tag = "Admission — Document types",
    params(("id" = Uuid, Path, description = "Document type ID")),
    security(("bearerAuth" = [])),
    responses(
        (status = 204, description = "Document type deleted"),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_document_type(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["admission-document-types.delete"])?;
    let actor_id = user.user_uuid()?;
    use_cases::delete::execute(&state, actor_id, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
