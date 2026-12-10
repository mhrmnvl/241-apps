pub mod files;
pub mod media;

use utoipa::OpenApi;

pub fn merge_openapi(doc: &mut utoipa::openapi::OpenApi) {
    doc.merge(files::FilesApi::openapi());
    doc.merge(media::MediaApi::openapi());
}
