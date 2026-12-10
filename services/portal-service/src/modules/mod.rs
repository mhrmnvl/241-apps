pub mod files;
pub mod media;
pub mod posts;
pub mod taxonomy;

use utoipa::OpenApi;

pub fn merge_openapi(doc: &mut utoipa::openapi::OpenApi) {
    doc.merge(files::FilesApi::openapi());
    doc.merge(media::MediaApi::openapi());
    doc.merge(posts::PostsApi::openapi());
    doc.merge(taxonomy::TaxonomyApi::openapi());
}
