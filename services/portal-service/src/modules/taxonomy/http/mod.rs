mod categories;
mod tags;

use axum::Router;
use utoipa::OpenApi;

use super::domain::{
    CreateCategoryInput, CreateTagInput, PostCategoryDto, PostCategoryRefDto, PostTagDto,
    PostTagRefDto, PublicPostCategoryDto, UpdateCategoryInput, UpdateTagInput,
};
use crate::shared::error::CategoryInUseConflictEnvelope;
use crate::state::PortalState;

#[derive(OpenApi)]
#[openapi(
    paths(
        categories::handle_list_categories,
        categories::handle_create_category,
        categories::handle_update_category,
        categories::handle_delete_category,
        categories::handle_list_public_categories,
        tags::handle_list_tags,
        tags::handle_create_tag,
        tags::handle_update_tag,
        tags::handle_delete_tag,
        tags::handle_list_public_tags,
    ),
    components(schemas(
        PostCategoryDto,
        PublicPostCategoryDto,
        PostCategoryRefDto,
        CreateCategoryInput,
        UpdateCategoryInput,
        PostTagDto,
        PostTagRefDto,
        CreateTagInput,
        UpdateTagInput,
        CategoryInUseConflictEnvelope,
    ))
)]
pub(crate) struct TaxonomyApi;

pub(crate) fn router() -> Router<PortalState> {
    categories::router().merge(tags::router())
}
