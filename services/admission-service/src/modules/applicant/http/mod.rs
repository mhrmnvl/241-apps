mod applicant_handlers;
mod public_handlers;
mod upload_handlers;

use axum::Router;
use axum::routing::{get, post, put};
use utoipa::OpenApi;

use crate::modules::applicant::domain::dto::{
    AdmissionAttachmentDto, AdmissionGradeDto, DocumentTypeWithDueDateDto, DocumentUploadForm,
    FormOptionDto, FormOptionsDto, PublicRegisterApplicantRequest, RegisteredApplicantDto,
    UploadPaymentProofForm,
};
use crate::modules::applicant::domain::dto_detail::{ApplicationDetailDto, MyApplicationDto};
use crate::modules::applicant::domain::dto_parts::{
    AdmissionDocumentDto, AdmissionPaymentDto, ApplicationAchievementDto, ApplicationParentDto,
    ApplicationScholarshipDto, ApplicationUserSummaryDto, ApplicationWaveDto, NamedRefDto,
};
use crate::modules::applicant::domain::dto_request::{
    UpdateApplicationAchievementRequest, UpdateApplicationParentRequest,
    UpdateApplicationScholarshipRequest, UpdateMyApplicationRequest,
};
use crate::modules::bank_accounts::BankAccountRefDto;
use crate::modules::document_types::DocumentTypeSummaryDto;
use crate::modules::files::FileSummaryDto;
use crate::modules::waves::dto::AcademicYearRefDto;
use crate::state::AdmissionState;

#[derive(OpenApi)]
#[openapi(
    paths(
        public_handlers::handle_get_grades,
        public_handlers::handle_register,
        applicant_handlers::handle_get_form_options,
        applicant_handlers::handle_get_my_application,
        applicant_handlers::handle_ensure_my_application,
        applicant_handlers::handle_update_my_application,
        applicant_handlers::handle_submit_my_application,
        upload_handlers::handle_upload_document,
        upload_handlers::handle_upload_attachment,
        upload_handlers::handle_upload_payment_proof
    ),
    components(schemas(
        AdmissionGradeDto,
        PublicRegisterApplicantRequest,
        RegisteredApplicantDto,
        FormOptionDto,
        FormOptionsDto,
        BankAccountRefDto,
        AdmissionAttachmentDto,
        DocumentTypeWithDueDateDto,
        DocumentUploadForm,
        UploadPaymentProofForm,
        UpdateApplicationParentRequest,
        UpdateApplicationAchievementRequest,
        UpdateApplicationScholarshipRequest,
        UpdateMyApplicationRequest,
        NamedRefDto,
        AcademicYearRefDto,
        ApplicationUserSummaryDto,
        ApplicationWaveDto,
        ApplicationParentDto,
        ApplicationAchievementDto,
        ApplicationScholarshipDto,
        AdmissionDocumentDto,
        DocumentTypeSummaryDto,
        AdmissionPaymentDto,
        FileSummaryDto,
        ApplicationDetailDto,
        MyApplicationDto
    ))
)]
pub(crate) struct ApplicantApi;

pub(super) fn router() -> Router<AdmissionState> {
    Router::new()
        .route(
            "/admissions/grades",
            get(public_handlers::handle_get_grades),
        )
        .route(
            "/admissions/register",
            post(public_handlers::handle_register),
        )
        .route(
            "/admissions/form-options",
            get(applicant_handlers::handle_get_form_options),
        )
        .route(
            "/admissions/my-application",
            get(applicant_handlers::handle_get_my_application)
                .patch(applicant_handlers::handle_update_my_application),
        )
        .route(
            "/admissions/my-application/ensure",
            post(applicant_handlers::handle_ensure_my_application),
        )
        .route(
            "/admissions/my-application/submit",
            post(applicant_handlers::handle_submit_my_application),
        )
}

pub(super) fn upload_router() -> Router<AdmissionState> {
    Router::new()
        .route(
            "/admissions/my-application/documents/{typeCode}",
            put(upload_handlers::handle_upload_document),
        )
        .route(
            "/admissions/my-application/attachments",
            post(upload_handlers::handle_upload_attachment),
        )
        .route(
            "/admissions/my-application/payment",
            put(upload_handlers::handle_upload_payment_proof),
        )
}
