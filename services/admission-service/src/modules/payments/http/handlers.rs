use axum::Json;
use axum::extract::multipart::MultipartRejection;
use axum::extract::{Multipart, Path, Query, State};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::applicant::UploadPaymentProofInput;
use crate::modules::payments::domain::dto::{
    AddPaymentForm, CancelPaymentRequest, EligibleApplicationDto, EligibleApplicationsQuery,
    PaymentDecisionDto, PaymentQueueMetaDto, PaymentQueueQuery, PaymentQueueRowDto,
    VerifyPaymentInput, VerifyPaymentRequest,
};
use crate::modules::payments::use_cases;
use crate::shared::response::QueueResponse;
use crate::shared::upload::{extract_multipart_parts, map_multipart_rejection};
use crate::state::AdmissionState;

#[utoipa::path(
    get,
    path = "/admissions/payments",
    operation_id = "handle_get_payments_queue",
    tag = "Admission — Payments",
    params(PaymentQueueQuery),
    security(("bearerAuth" = [])),
    responses(
        (status = 200, body = QueueResponse<PaymentQueueRowDto, PaymentQueueMetaDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_queue(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Query(query): Query<PaymentQueueQuery>,
) -> Result<QueueResponse<PaymentQueueRowDto, PaymentQueueMetaDto>, AppError> {
    assert_permissions(&user, &["admission-payments.read"])?;
    use_cases::queue::execute(&state, query).await
}

#[utoipa::path(
    get,
    path = "/admissions/payments/eligible-applications",
    tag = "Admission — Payments",
    params(EligibleApplicationsQuery),
    security(("bearerAuth" = [])),
    responses(
        (status = 200, body = ApiResponse<Vec<EligibleApplicationDto>>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_eligible(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Query(query): Query<EligibleApplicationsQuery>,
) -> Result<ApiResponse<Vec<EligibleApplicationDto>>, AppError> {
    assert_permissions(&user, &["admission-payments.create"])?;
    Ok(ApiResponse::ok(
        use_cases::eligible::execute(&state, query).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/admissions/payments",
    tag = "Admission — Payments",
    request_body(content = AddPaymentForm, content_type = "multipart/form-data"),
    security(("bearerAuth" = [])),
    responses(
        (status = 201, body = ApiResponse<PaymentDecisionDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope),
        (status = 413, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_add_payment(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    multipart: Result<Multipart, MultipartRejection>,
) -> Result<ApiResponse<PaymentDecisionDto>, AppError> {
    assert_permissions(&user, &["admission-payments.create"])?;
    let admin_id = user.user_uuid()?;
    let multipart = multipart.map_err(|err| map_multipart_rejection(&err))?;
    let mut parts = extract_multipart_parts(multipart).await?;
    let app_raw = parts.fields.remove("applicationId").unwrap_or_default();
    let application_id = Uuid::parse_str(app_raw.trim())
        .map_err(|_| AppError::bad_request("Pendaftaran tidak valid"))?;
    let bank_raw = parts.fields.remove("bankAccountId").unwrap_or_default();
    let bank_account_id = Uuid::parse_str(bank_raw.trim())
        .map_err(|_| AppError::bad_request("Rekening tujuan tidak valid"))?;
    let input = UploadPaymentProofInput {
        application_id,
        uploaded_by: admin_id,
        bank_name: parts.fields.remove("bankName").unwrap_or_default(),
        bank_account_id,
        sender_account_name: parts.fields.remove("senderAccountName").unwrap_or_default(),
        transfer_date: parts.fields.remove("transferDate").unwrap_or_default(),
        file: parts.file,
    };
    Ok(ApiResponse::created(
        use_cases::add::execute(&state, input).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/admissions/payments/{applicationId}/verify",
    operation_id = "handle_verify_queue_payment",
    tag = "Admission — Payments",
    params(("applicationId" = Uuid, Path, description = "Application ID")),
    request_body = VerifyPaymentRequest,
    security(("bearerAuth" = [])),
    responses(
        (status = 200, body = ApiResponse<PaymentDecisionDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_verify_payment(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Path(application_id): Path<Uuid>,
    Json(body): Json<VerifyPaymentRequest>,
) -> Result<ApiResponse<PaymentDecisionDto>, AppError> {
    assert_permissions(&user, &["admission-payments.verify"])?;
    let admin_id = user.user_uuid()?;
    let verified = use_cases::verify::verify_payment(
        &state,
        VerifyPaymentInput {
            application_id,
            status: body.status,
            note: body.note,
            admin_id,
        },
    )
    .await?;
    Ok(ApiResponse::ok(PaymentDecisionDto::from(verified)))
}

#[utoipa::path(
    post,
    path = "/admissions/payments/{applicationId}/cancel",
    tag = "Admission — Payments",
    params(("applicationId" = Uuid, Path, description = "Application ID")),
    request_body = CancelPaymentRequest,
    security(("bearerAuth" = [])),
    responses(
        (status = 201, body = ApiResponse<PaymentDecisionDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_cancel_payment(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Path(application_id): Path<Uuid>,
    Json(body): Json<CancelPaymentRequest>,
) -> Result<ApiResponse<PaymentDecisionDto>, AppError> {
    assert_permissions(&user, &["admission-payments.verify"])?;
    let actor_id = user.user_uuid()?;
    Ok(ApiResponse::created(
        use_cases::cancel::execute(&state, actor_id, application_id, &body.note).await?,
    ))
}
