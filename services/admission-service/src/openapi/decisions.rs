use utoipa::OpenApi;
use utoipa::openapi::OpenApi as OpenApiDoc;

use crate::modules::decisions::DecisionsApi;

pub(super) fn merge_decisions(doc: &mut OpenApiDoc) {
    doc.merge(DecisionsApi::openapi());
}
