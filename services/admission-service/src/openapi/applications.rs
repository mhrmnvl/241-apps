use utoipa::OpenApi;
use utoipa::openapi::OpenApi as OpenApiDoc;

use crate::modules::applications::ApplicationsApi;

pub(super) fn merge_applications(doc: &mut OpenApiDoc) {
    doc.merge(ApplicationsApi::openapi());
}
