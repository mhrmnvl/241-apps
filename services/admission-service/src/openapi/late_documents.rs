use utoipa::OpenApi;
use utoipa::openapi::OpenApi as OpenApiDoc;

use crate::modules::late_documents::LateDocumentsApi;

pub(super) fn merge_late_documents(doc: &mut OpenApiDoc) {
    doc.merge(LateDocumentsApi::openapi());
}
