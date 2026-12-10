use utoipa::OpenApi;
use utoipa::openapi::OpenApi as OpenApiDoc;

use crate::modules::enrollments::EnrollmentsApi;

pub(super) fn merge_enrollments(doc: &mut OpenApiDoc) {
    doc.merge(EnrollmentsApi::openapi());
}
