use utoipa::OpenApi;
use utoipa::openapi::OpenApi as OpenApiDoc;

use crate::modules::internal::InternalApi;

pub(super) fn merge_internal(doc: &mut OpenApiDoc) {
    doc.merge(InternalApi::openapi());
}
