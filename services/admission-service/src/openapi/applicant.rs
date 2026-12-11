use utoipa::OpenApi;
use utoipa::openapi::OpenApi as OpenApiDoc;

use crate::modules::applicant::ApplicantApi;

pub(super) fn merge_applicant(doc: &mut OpenApiDoc) {
    doc.merge(ApplicantApi::openapi());
}
