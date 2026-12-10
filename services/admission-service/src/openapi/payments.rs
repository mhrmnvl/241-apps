use utoipa::OpenApi;
use utoipa::openapi::OpenApi as OpenApiDoc;

use crate::modules::payments::PaymentsApi;

pub(super) fn merge_payments(doc: &mut OpenApiDoc) {
    doc.merge(PaymentsApi::openapi());
}
