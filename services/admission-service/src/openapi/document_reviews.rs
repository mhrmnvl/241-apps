use utoipa::OpenApi;
use utoipa::openapi::OpenApi as OpenApiDoc;

use crate::modules::document_reviews::DocumentReviewsApi;

pub(super) fn merge_document_reviews(doc: &mut OpenApiDoc) {
    doc.merge(DocumentReviewsApi::openapi());
}
