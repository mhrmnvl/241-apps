use axum::Json;
use axum::extract::multipart::MultipartRejection;
use axum::extract::{Multipart, Path, Query, State};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::late_documents::domain::dto::{
    DecideLateDocumentRequest, LateDocumentMetaDto, LateDocumentQuery, LateDocumentRowDto,
    LateDocumentSavedDto, UploadLateDocumentForm,
};
use crate::modules::late_documents::use_cases;
use crate::shared::response::QueueResponse;
use crate::shared::upload::{extract_multipart_file, map_multipart_rejection};
use crate::state::AdmissionState;

#[utoipa::path(
    get,
    path = "/admissions/late-documents",
    tag = "Admission — Late documents",
    params(LateDocumentQuery),
    security(("bearerAuth" = [])),
    responses(
        (status = 200, body = QueueResponse<LateDocumentRowDto, LateDocumentMetaDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_late_documents(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Query(query): Query<LateDocumentQuery>,
) -> Result<QueueResponse<LateDocumentRowDto, LateDocumentMetaDto>, AppError> {
    assert_permissions(&user, &["admission-late-documents.read"])?;
    use_cases::list_late_documents(&state, query).await
}

#[utoipa::path(
    post,
    path = "/admissions/late-documents/{applicationId}/documents/{documentTypeId}",
    tag = "Admission — Late documents",
    params(
        ("applicationId" = Uuid, Path, description = "Application ID"),
        ("documentTypeId" = Uuid, Path, description = "Document type ID")
    ),
    request_body(content = UploadLateDocumentForm, content_type = "multipart/form-data"),
    security(("bearerAuth" = [])),
    responses(
        (status = 201, body = ApiResponse<LateDocumentSavedDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 413, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_upload_late_document(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Path((application_id, document_type_id)): Path<(Uuid, Uuid)>,
    multipart: Result<Multipart, MultipartRejection>,
) -> Result<ApiResponse<LateDocumentSavedDto>, AppError> {
    assert_permissions(&user, &["admission-late-documents.upload"])?;
    let admin_id = user.user_uuid()?;
    let multipart = multipart.map_err(|err| map_multipart_rejection(&err))?;
    let file = extract_multipart_file(multipart).await?;
    Ok(ApiResponse::created(
        use_cases::upload_late_document(&state, application_id, document_type_id, admin_id, file)
            .await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/admissions/late-documents/{applicationId}/documents/{documentId}",
    tag = "Admission — Late documents",
    params(
        ("applicationId" = Uuid, Path, description = "Application ID"),
        ("documentId" = Uuid, Path, description = "Document ID")
    ),
    request_body = DecideLateDocumentRequest,
    security(("bearerAuth" = [])),
    responses(
        (status = 200, body = ApiResponse<LateDocumentSavedDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_decide_late_document(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Path((application_id, document_id)): Path<(Uuid, Uuid)>,
    Json(body): Json<DecideLateDocumentRequest>,
) -> Result<ApiResponse<LateDocumentSavedDto>, AppError> {
    assert_permissions(&user, &["admission-late-documents.verify"])?;
    let admin_id = user.user_uuid()?;
    Ok(ApiResponse::ok(
        use_cases::decide_late_document(&state, application_id, document_id, admin_id, body)
            .await?,
    ))
}
