use axum::extract::multipart::MultipartRejection;
use axum::extract::{Multipart, Path, State};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::applicant::domain::dto::{
    AdmissionAttachmentDto, DocumentUploadForm, UploadPaymentProofForm, UploadPaymentProofInput,
};
use crate::modules::applicant::domain::dto_parts::{AdmissionDocumentDto, AdmissionPaymentDto};
use crate::modules::applicant::use_cases::{upload_attachment, upload_doc, upload_payment};
use crate::shared::upload::{
    extract_multipart_file, extract_multipart_parts, map_multipart_rejection,
};
use crate::state::AdmissionState;

#[utoipa::path(
    put,
    path = "/admissions/my-application/documents/{typeCode}",
    tag = "Admission — Applicant",
    params(("typeCode" = String, Path, description = "Document type code")),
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
pub(crate) async fn handle_upload_document(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Path(type_code): Path<String>,
    multipart: Result<Multipart, MultipartRejection>,
) -> Result<ApiResponse<AdmissionDocumentDto>, AppError> {
    assert_permissions(&user, &["admissions.apply"])?;
    let user_id = user.user_uuid()?;
    let multipart = multipart.map_err(|err| map_multipart_rejection(&err))?;
    let file = extract_multipart_file(multipart).await?;
    Ok(ApiResponse::ok(
        upload_doc::upload_my_document(&state, user_id, &type_code, Some(file)).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/admissions/my-application/attachments",
    tag = "Admission — Applicant",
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
pub(crate) async fn handle_upload_attachment(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    multipart: Result<Multipart, MultipartRejection>,
) -> Result<ApiResponse<AdmissionAttachmentDto>, AppError> {
    assert_permissions(&user, &["admissions.apply"])?;
    let user_id = user.user_uuid()?;
    let multipart = multipart.map_err(|err| map_multipart_rejection(&err))?;
    let file = extract_multipart_file(multipart).await?;
    Ok(ApiResponse::created(
        upload_attachment::upload_my_attachment(&state, user_id, Some(file)).await?,
    ))
}

#[utoipa::path(
    put,
    path = "/admissions/my-application/payment",
    tag = "Admission — Applicant",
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
pub(crate) async fn handle_upload_payment_proof(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    multipart: Result<Multipart, MultipartRejection>,
) -> Result<ApiResponse<AdmissionPaymentDto>, AppError> {
    assert_permissions(&user, &["admissions.apply"])?;
    let user_id = user.user_uuid()?;
    let multipart = multipart.map_err(|err| map_multipart_rejection(&err))?;
    let mut parts = extract_multipart_parts(multipart).await?;
    let bank_account_raw = parts.fields.remove("bankAccountId").unwrap_or_default();
    let bank_account_id = Uuid::parse_str(bank_account_raw.trim())
        .map_err(|_| AppError::bad_request("Rekening tujuan tidak valid"))?;
    let input = UploadPaymentProofInput {
        application_id: Uuid::nil(),
        uploaded_by: user_id,
        bank_name: parts.fields.remove("bankName").unwrap_or_default(),
        bank_account_id,
        sender_account_name: parts.fields.remove("senderAccountName").unwrap_or_default(),
        transfer_date: parts.fields.remove("transferDate").unwrap_or_default(),
        file: parts.file,
    };
    Ok(ApiResponse::ok(
        upload_payment::upload_my_payment_proof(&state, user_id, input).await?,
    ))
}
