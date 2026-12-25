mod domain;
mod http;
mod repo;
mod use_cases;

use axum::Router;

use crate::state::AdmissionState;

pub(crate) use domain::dto::{
    AdmissionAttachmentDto, RegisterApplicantInput, RegisteredApplicantDto, UploadPaymentProofInput,
};
pub(crate) use domain::dto::{DocumentUploadForm, UploadPaymentProofForm};
pub(crate) use domain::dto_detail::ApplicationDetailDto;
pub(crate) use domain::dto_parts::{
    AdmissionDocumentDto, AdmissionPaymentDto, ApplicationParentDto, ApplicationUserSummaryDto,
    NamedRefDto,
};
pub(crate) use domain::dto_request::UpdateMyApplicationRequest;
pub(crate) use http::ApplicantApi;
pub(crate) use repo::reader::find_application_detail_by_id;
pub(crate) use repo::reader_queries::{load_document_by_id, load_payment_by_id};
pub(crate) use use_cases::register::register_applicant;
pub(crate) use use_cases::submit::submit_application_by_id;
pub(crate) use use_cases::update::update_application_by_id;
pub(crate) use use_cases::upload_attachment::upload_attachment_for_application;
pub(crate) use use_cases::upload_doc::upload_document_for_application;
pub(crate) use use_cases::upload_payment::upload_payment_proof_for_application;

pub(crate) fn router() -> Router<AdmissionState> {
    http::router()
}

pub(crate) fn upload_router() -> Router<AdmissionState> {
    http::upload_router()
}
