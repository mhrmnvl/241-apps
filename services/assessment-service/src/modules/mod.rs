pub(crate) mod assessment;

use axum::Router;
use utoipa::OpenApi as _;

use crate::state::AssessmentState;

pub(crate) fn standard_router() -> Router<AssessmentState> {
    Router::new().merge(assessment::router())
}

pub(crate) fn bulk_router() -> Router<AssessmentState> {
    Router::new().merge(assessment::bulk_router())
}

pub(crate) fn merge_openapi(doc: &mut utoipa::openapi::OpenApi) {
    doc.merge(assessment::AssessmentApi::openapi());
}
