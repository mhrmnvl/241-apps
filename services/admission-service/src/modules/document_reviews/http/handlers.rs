use axum::Json;
use axum::extract::{Path, Query, State};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::document_reviews::domain::dto::{
    DocumentReviewDto, DocumentReviewMetaDto, DocumentReviewQuery, DocumentReviewRowDto,
    DocumentReviewSendDto, ReviewDocumentDto, SaveDocumentDecisionRequest,
    SendDocumentReviewRequest,
};
use crate::modules::document_reviews::use_cases;
use crate::shared::response::QueueResponse;
use crate::state::AdmissionState;

#[utoipa::path(
    get,
    path = "/admissions/document-reviews",
    operation_id = "handle_get_document_reviews_queue",
    tag = "Admission — Document review",
    params(DocumentReviewQuery),
    security(("bearerAuth" = [])),
    responses(
        (status = 200, body = QueueResponse<DocumentReviewRowDto, DocumentReviewMetaDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_queue(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Query(query): Query<DocumentReviewQuery>,
) -> Result<QueueResponse<DocumentReviewRowDto, DocumentReviewMetaDto>, AppError> {
    assert_permissions(&user, &["admission-documents.read"])?;
    use_cases::get_queue(&state, query).await
}

#[utoipa::path(
    get,
    path = "/admissions/document-reviews/{applicationId}",
    tag = "Admission — Document review",
    params(("applicationId" = Uuid, Path, description = "Application ID")),
    security(("bearerAuth" = [])),
    responses(
        (status = 200, body = ApiResponse<DocumentReviewDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_detail(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Path(application_id): Path<Uuid>,
) -> Result<ApiResponse<DocumentReviewDto>, AppError> {
    assert_permissions(&user, &["admission-documents.read"])?;
    Ok(ApiResponse::ok(
        use_cases::get_detail(&state, application_id).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/admissions/document-reviews/{applicationId}/documents/{documentId}",
    tag = "Admission — Document review",
    params(
        ("applicationId" = Uuid, Path, description = "Application ID"),
        ("documentId" = Uuid, Path, description = "Document ID")
    ),
    request_body = SaveDocumentDecisionRequest,
    security(("bearerAuth" = [])),
    responses(
        (status = 200, body = ApiResponse<ReviewDocumentDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_save_decision(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Path((application_id, document_id)): Path<(Uuid, Uuid)>,
    Json(body): Json<SaveDocumentDecisionRequest>,
) -> Result<ApiResponse<ReviewDocumentDto>, AppError> {
    assert_permissions(&user, &["admission-documents.verify"])?;
    let admin_id = user.user_uuid()?;
    Ok(ApiResponse::ok(
        use_cases::save_decision(&state, application_id, document_id, admin_id, body).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/admissions/document-reviews/{applicationId}/send",
    tag = "Admission — Document review",
    params(("applicationId" = Uuid, Path, description = "Application ID")),
    request_body = SendDocumentReviewRequest,
    security(("bearerAuth" = [])),
    responses(
        (status = 201, body = ApiResponse<DocumentReviewSendDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_send_review(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Path(application_id): Path<Uuid>,
    body: Option<Json<SendDocumentReviewRequest>>,
) -> Result<ApiResponse<DocumentReviewSendDto>, AppError> {
    assert_permissions(&user, &["admission-documents.verify"])?;
    let admin_id = user.user_uuid()?;
    let req = body.map(|Json(b)| b).unwrap_or_default();
    Ok(ApiResponse::created(
        use_cases::send_review(&state, application_id, admin_id, req).await?,
    ))
}
