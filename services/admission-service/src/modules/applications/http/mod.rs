mod action_handlers;
mod admin_handlers;
mod registration_handlers;
mod registration_upload_handlers;

use axum::Router;
use axum::routing::{get, patch, post, put};
use utoipa::OpenApi;

use crate::modules::applications::domain::dto::{
    AcceptApplicationRequest, AdminRegisterApplicantRequest, AdmissionStatsDto,
    ApplicationReviewDto, EnrollApplicantRequest, EnrolledApplicationDto,
    EnrolledStudentSummaryDto, RejectApplicationRequest, RequestRevisionRequest,
    VerifyDocumentRequest, VerifyDocumentStatus, WaveStatsDto,
};
use crate::modules::applications::domain::dto_summary::{
    ApplicationSummaryCountDto, ApplicationSummaryDto, ApplicationSummaryPaymentDto,
    ApplicationSummaryWaveDto,
};
use crate::state::AdmissionState;

#[derive(OpenApi)]
#[openapi(
    paths(
        admin_handlers::handle_get_stats,
        admin_handlers::handle_list_applications,
        admin_handlers::handle_get_application,
        registration_handlers::handle_admin_register,
        registration_handlers::handle_admin_update_form,
        registration_handlers::handle_admin_submit,
        registration_upload_handlers::handle_admin_upload_document,
        registration_upload_handlers::handle_admin_upload_attachment,
        registration_upload_handlers::handle_admin_upload_payment_proof,
        admin_handlers::handle_verify_document,
        admin_handlers::handle_verify_payment,
        action_handlers::handle_request_revision,
        action_handlers::handle_verify_application,
        action_handlers::handle_accept_application,
        action_handlers::handle_reject_application,
        action_handlers::handle_enroll_applicant
    ),
    components(schemas(
        WaveStatsDto,
        AdmissionStatsDto,
        ApplicationSummaryWaveDto,
        ApplicationSummaryPaymentDto,
        ApplicationSummaryCountDto,
        ApplicationSummaryDto,
        ApplicationReviewDto,
        AdminRegisterApplicantRequest,
        VerifyDocumentStatus,
        VerifyDocumentRequest,
        RequestRevisionRequest,
        AcceptApplicationRequest,
        RejectApplicationRequest,
        EnrollApplicantRequest,
        EnrolledStudentSummaryDto,
        EnrolledApplicationDto
    ))
)]
pub(crate) struct ApplicationsApi;

pub(super) fn router() -> Router<AdmissionState> {
    Router::new()
        .route("/admissions/stats", get(admin_handlers::handle_get_stats))
        .route(
            "/admissions/applications",
            get(admin_handlers::handle_list_applications)
                .post(registration_handlers::handle_admin_register),
        )
        .route(
            "/admissions/applications/{id}",
            get(admin_handlers::handle_get_application),
        )
        .route(
            "/admissions/applications/{id}/form",
            patch(registration_handlers::handle_admin_update_form),
        )
        .route(
            "/admissions/applications/{id}/submit",
            post(registration_handlers::handle_admin_submit),
        )
        .route(
            "/admissions/applications/{id}/documents/{docId}/verify",
            patch(admin_handlers::handle_verify_document),
        )
        .route(
            "/admissions/applications/{id}/payment/verify",
            patch(admin_handlers::handle_verify_payment),
        )
        .route(
            "/admissions/applications/{id}/request-revision",
            post(action_handlers::handle_request_revision),
        )
        .route(
            "/admissions/applications/{id}/verify",
            post(action_handlers::handle_verify_application),
        )
        .route(
            "/admissions/applications/{id}/accept",
            post(action_handlers::handle_accept_application),
        )
        .route(
            "/admissions/applications/{id}/reject",
            post(action_handlers::handle_reject_application),
        )
        .route(
            "/admissions/applications/{id}/enroll",
            post(action_handlers::handle_enroll_applicant),
        )
}

pub(super) fn upload_router() -> Router<AdmissionState> {
    Router::new()
        .route(
            "/admissions/applications/{id}/documents/{typeCode}",
            put(registration_upload_handlers::handle_admin_upload_document),
        )
        .route(
            "/admissions/applications/{id}/attachments",
            post(registration_upload_handlers::handle_admin_upload_attachment),
        )
        .route(
            "/admissions/applications/{id}/payment",
            put(registration_upload_handlers::handle_admin_upload_payment_proof),
        )
}
