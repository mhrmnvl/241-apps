use utoipa::OpenApi;
use utoipa::openapi::OpenApi as OpenApiDoc;

use crate::modules::downloads::DownloadsApi;
use crate::modules::landing::LandingApi;

pub(super) fn merge_content(doc: &mut OpenApiDoc) {
    doc.merge(DownloadsApi::openapi());
    doc.merge(LandingApi::openapi());
}
