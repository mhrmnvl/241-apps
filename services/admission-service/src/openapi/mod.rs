mod applicant;
mod applications;
mod catalog;
mod content;
mod decisions;
mod document_reviews;
mod enrollments;
mod internal;
mod late_documents;
mod payments;

use platform_core::openapi::document;
use utoipa::OpenApi;
use utoipa::openapi::OpenApi as OpenApiDoc;

use crate::shared::enums::{
    AdmissionDocumentRequirement, AdmissionDocumentStatus, AdmissionNotificationType,
    AdmissionPaymentStatus, AdmissionStatus, AdmissionType, ParentRelation,
};
use platform_core::gender::UserGender;

#[derive(OpenApi)]
#[openapi(
    info(title = "241 Admission Service API"),
    components(schemas(
        UserGender,
        AdmissionType,
        AdmissionStatus,
        AdmissionDocumentRequirement,
        AdmissionDocumentStatus,
        AdmissionPaymentStatus,
        AdmissionNotificationType,
        ParentRelation,
    ))
)]
pub struct AdmissionOpenApi;

pub fn build_openapi_document() -> OpenApiDoc {
    let mut doc = AdmissionOpenApi::openapi();
    catalog::merge_catalog(&mut doc);
    content::merge_content(&mut doc);
    applicant::merge_applicant(&mut doc);
    applications::merge_applications(&mut doc);
    document_reviews::merge_document_reviews(&mut doc);
    payments::merge_payments(&mut doc);
    decisions::merge_decisions(&mut doc);
    enrollments::merge_enrollments(&mut doc);
    late_documents::merge_late_documents(&mut doc);
    internal::merge_internal(&mut doc);
    document(doc, env!("CARGO_PKG_VERSION"))
}
