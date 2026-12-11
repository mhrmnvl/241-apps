mod domain;
mod http;
mod repo;
mod use_cases;

use axum::Router;

use crate::state::AdmissionState;

pub use domain::dto::{
    AdmissionAttachmentDto, AdmissionGradeDto, DocumentTypeWithDueDateDto, FormOptionDto,
    FormOptionsDto, PublicRegisterApplicantRequest, RegisterApplicantInput, RegisteredApplicantDto,
    UploadPaymentProofInput,
};
pub(crate) use domain::dto::{DocumentUploadForm, UploadPaymentProofForm};
pub use domain::dto_detail::{ApplicationDetailDto, MyApplicationDto};
pub use domain::dto_parts::{
    AdmissionDocumentDto, AdmissionPaymentDto, ApplicationAchievementDto, ApplicationParentDto,
    ApplicationScholarshipDto, ApplicationUserSummaryDto, ApplicationWaveDto, NamedRefDto,
};
pub use domain::dto_request::{
    UpdateApplicationAchievementRequest, UpdateApplicationParentRequest,
    UpdateApplicationScholarshipRequest, UpdateMyApplicationRequest,
};
pub(crate) use http::ApplicantApi;
pub use repo::reader::find_application_detail_by_id;
pub use repo::reader_queries::{load_document_by_id, load_payment_by_id};
pub use use_cases::late_due_dates::with_late_due_dates;
pub use use_cases::register::register_applicant;
pub use use_cases::submit::submit_application_by_id;
pub use use_cases::update::update_application_by_id;
pub use use_cases::upload_attachment::upload_attachment_for_application;
pub use use_cases::upload_doc::upload_document_for_application;
pub use use_cases::upload_payment::upload_payment_proof_for_application;

pub(crate) fn router() -> Router<AdmissionState> {
    http::router()
}

pub(crate) fn upload_router() -> Router<AdmissionState> {
    http::upload_router()
}
