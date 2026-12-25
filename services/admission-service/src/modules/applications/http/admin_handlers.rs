use axum::Json;
use axum::extract::{Path, Query, State};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::profiles::with_actor_names;
use platform_core::response::ApiResponse;
use uuid::Uuid;

use crate::modules::applicant::{AdmissionDocumentDto, AdmissionPaymentDto};
use crate::modules::applications::domain::dto::{
    AdmissionStatsDto, ApplicationReviewDto, ListApplicationsQuery, StatsQuery,
    VerifyDocumentRequest,
};
use crate::modules::applications::domain::dto_summary::ApplicationSummaryDto;
use crate::modules::applications::use_cases;
use crate::modules::payments::{VerifyPaymentInput, VerifyPaymentRequest, verify_payment};
use crate::shared::response::{PageMeta, QueueResponse};
use crate::state::AdmissionState;

#[utoipa::path(
    get,
    path = "/admissions/stats",
    tag = "Admission — Admin",
    params(StatsQuery),
    security(("bearerAuth" = [])),
    responses(
        (status = 200, body = ApiResponse<AdmissionStatsDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_stats(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Query(query): Query<StatsQuery>,
) -> Result<ApiResponse<AdmissionStatsDto>, AppError> {
    assert_permissions(&user, &["admissions.read"])?;
    Ok(ApiResponse::ok(
        use_cases::stats::execute(&state, query).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/admissions/applications",
    tag = "Admission — Admin",
    params(ListApplicationsQuery),
    security(("bearerAuth" = [])),
    responses(
        (status = 200, body = QueueResponse<ApplicationSummaryDto, PageMeta>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_applications(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Query(query): Query<ListApplicationsQuery>,
) -> Result<QueueResponse<ApplicationSummaryDto, PageMeta>, AppError> {
    assert_permissions(&user, &["admissions.read"])?;
    use_cases::list::execute(&state, query).await
}

#[utoipa::path(
    get,
    path = "/admissions/applications/{id}",
    tag = "Admission — Admin",
    params(("id" = Uuid, Path, description = "Application ID")),
    security(("bearerAuth" = [])),
    responses(
        (status = 200, body = ApiResponse<ApplicationReviewDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_application(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<ApplicationReviewDto>, AppError> {
    assert_permissions(&user, &["admissions.read"])?;
    let application = use_cases::detail::execute(&state, id).await?;
    Ok(with_actor_names(&state, ApiResponse::ok(application)).await)
}

#[utoipa::path(
    patch,
    path = "/admissions/applications/{id}/documents/{docId}/verify",
    tag = "Admission — Admin",
    params(
        ("id" = Uuid, Path, description = "Application ID"),
        ("docId" = Uuid, Path, description = "Document ID")
    ),
    request_body = VerifyDocumentRequest,
    security(("bearerAuth" = [])),
    responses(
        (status = 200, body = ApiResponse<AdmissionDocumentDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_verify_document(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Path((id, doc_id)): Path<(Uuid, Uuid)>,
    Json(body): Json<VerifyDocumentRequest>,
) -> Result<ApiResponse<AdmissionDocumentDto>, AppError> {
    assert_permissions(&user, &["admission-documents.verify"])?;
    let admin_id = user.user_uuid()?;
    let document = use_cases::verify_doc::execute(&state, id, doc_id, admin_id, body).await?;
    Ok(with_actor_names(&state, ApiResponse::ok(document)).await)
}

#[utoipa::path(
    patch,
    path = "/admissions/applications/{id}/payment/verify",
    operation_id = "handle_verify_application_payment",
    tag = "Admission — Admin",
    params(("id" = Uuid, Path, description = "Application ID")),
    request_body = VerifyPaymentRequest,
    security(("bearerAuth" = [])),
    responses(
        (status = 200, body = ApiResponse<AdmissionPaymentDto>),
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
    Path(id): Path<Uuid>,
    Json(body): Json<VerifyPaymentRequest>,
) -> Result<ApiResponse<AdmissionPaymentDto>, AppError> {
    assert_permissions(&user, &["admission-payments.verify"])?;
    let admin_id = user.user_uuid()?;
    let payment = verify_payment(
        &state,
        VerifyPaymentInput {
            application_id: id,
            status: body.status,
            note: body.note,
            admin_id,
        },
    )
    .await?;
    Ok(with_actor_names(&state, ApiResponse::ok(payment)).await)
}
