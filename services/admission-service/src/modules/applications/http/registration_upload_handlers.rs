use axum::extract::multipart::MultipartRejection;
use axum::extract::{Multipart, Path, State};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::applicant::{
    AdmissionAttachmentDto, AdmissionDocumentDto, AdmissionPaymentDto, DocumentUploadForm,
    UploadPaymentProofForm, UploadPaymentProofInput, upload_attachment_for_application,
    upload_document_for_application, upload_payment_proof_for_application,
};
use crate::shared::upload::{
    extract_multipart_file, extract_multipart_parts, map_multipart_rejection,
};
use crate::state::AdmissionState;

#[utoipa::path(
    put,
    path = "/admissions/applications/{id}/documents/{typeCode}",
    tag = "Admission — Admin Registration",
    params(
        ("id" = Uuid, Path, description = "Application ID"),
        ("typeCode" = String, Path, description = "Document type code")
    ),
    request_body(content = DocumentUploadForm, content_type = "multipart/form-data"),
    security(("bearerAuth" = [])),
    responses(
        (status = 200, body = ApiResponse<AdmissionDocumentDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 413, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_admin_upload_document(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Path((id, type_code)): Path<(Uuid, String)>,
    multipart: Result<Multipart, MultipartRejection>,
) -> Result<ApiResponse<AdmissionDocumentDto>, AppError> {
    assert_permissions(&user, &["admissions.create"])?;
    let admin_id = user.user_uuid()?;
    let multipart = multipart.map_err(|err| map_multipart_rejection(&err))?;
    let file = extract_multipart_file(multipart).await?;
    Ok(ApiResponse::ok(
        upload_document_for_application(&state, id, admin_id, &type_code, Some(file)).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/admissions/applications/{id}/attachments",
    tag = "Admission — Admin Registration",
    params(("id" = Uuid, Path, description = "Application ID")),
    request_body(content = DocumentUploadForm, content_type = "multipart/form-data"),
    security(("bearerAuth" = [])),
    responses(
        (status = 201, body = ApiResponse<AdmissionAttachmentDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 413, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_admin_upload_attachment(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Path(id): Path<Uuid>,
    multipart: Result<Multipart, MultipartRejection>,
) -> Result<ApiResponse<AdmissionAttachmentDto>, AppError> {
    assert_permissions(&user, &["admissions.create"])?;
    let admin_id = user.user_uuid()?;
    let multipart = multipart.map_err(|err| map_multipart_rejection(&err))?;
    let file = extract_multipart_file(multipart).await?;
    Ok(ApiResponse::created(
        upload_attachment_for_application(&state, id, admin_id, Some(file)).await?,
    ))
}

#[utoipa::path(
    put,
    path = "/admissions/applications/{id}/payment",
    tag = "Admission — Admin Registration",
    params(("id" = Uuid, Path, description = "Application ID")),
    request_body(content = UploadPaymentProofForm, content_type = "multipart/form-data"),
    security(("bearerAuth" = [])),
    responses(
        (status = 200, body = ApiResponse<AdmissionPaymentDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 413, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_admin_upload_payment_proof(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Path(id): Path<Uuid>,
    multipart: Result<Multipart, MultipartRejection>,
) -> Result<ApiResponse<AdmissionPaymentDto>, AppError> {
    assert_permissions(&user, &["admissions.create"])?;
    let admin_id = user.user_uuid()?;
    let multipart = multipart.map_err(|err| map_multipart_rejection(&err))?;
    let mut parts = extract_multipart_parts(multipart).await?;
    let bank_raw = parts.fields.remove("bankAccountId").unwrap_or_default();
    let bank_account_id = Uuid::parse_str(bank_raw.trim())
        .map_err(|_| AppError::bad_request("Rekening tujuan tidak valid"))?;
    let input = UploadPaymentProofInput {
        application_id: id,
        uploaded_by: admin_id,
        bank_name: parts.fields.remove("bankName").unwrap_or_default(),
        bank_account_id,
        sender_account_name: parts.fields.remove("senderAccountName").unwrap_or_default(),
        transfer_date: parts.fields.remove("transferDate").unwrap_or_default(),
        file: parts.file,
    };
    Ok(ApiResponse::ok(
        upload_payment_proof_for_application(&state, input).await?,
    ))
}
