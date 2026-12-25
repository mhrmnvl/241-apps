use platform_core::openapi::document;
use utoipa::OpenApi;

use crate::modules::enrollments::EnrollmentsApi;
use crate::modules::graduations::GraduationsApi;
use crate::modules::parents::ParentsApi;
use crate::modules::participant_numbers::ParticipantNumbersApi;
use crate::modules::promotions::PromotionsApi;
use crate::modules::student_parents::StudentParentsApi;
use crate::modules::students::StudentsApi;

#[derive(OpenApi)]
#[openapi(info(title = "241 Student Service API"))]
pub struct StudentOpenApi;

pub fn build_openapi_document() -> utoipa::openapi::OpenApi {
    let mut doc = StudentOpenApi::openapi();
    doc.merge(StudentsApi::openapi());
    doc.merge(ParticipantNumbersApi::openapi());
    doc.merge(ParentsApi::openapi());
    doc.merge(StudentParentsApi::openapi());
    doc.merge(EnrollmentsApi::openapi());
    doc.merge(GraduationsApi::openapi());
    doc.merge(PromotionsApi::openapi());
    document(doc, env!("CARGO_PKG_VERSION"))
}
