pub(crate) mod dto;
pub(crate) mod handlers;
pub(crate) mod internal_handlers;

use axum::Router;
use axum::routing::get;
use utoipa::OpenApi;

use crate::modules::parents::domain::{
    CreateParentInput, IncomeRange, ParentCountDto, ParentDto, ParentNamedRefDto,
    ParentOccupationCountDto, ParentStudentLinkDto, UpdateParentInput,
};
use crate::state::StudentState;

#[derive(OpenApi)]
#[openapi(
    paths(
        handlers::handle_list_parents,
        handlers::handle_get_parent,
        handlers::handle_create_parent,
        handlers::handle_update_parent,
        handlers::handle_delete_parent,
        internal_handlers::handle_count_by_occupation,
    ),
    components(schemas(
        IncomeRange,
        ParentNamedRefDto,
        ParentStudentLinkDto,
        ParentCountDto,
        ParentOccupationCountDto,
        ParentDto,
        CreateParentInput,
        UpdateParentInput,
    ))
)]
pub struct ParentsApi;

pub(crate) fn router() -> Router<StudentState> {
    Router::new()
        .route(
            "/parents",
            get(handlers::handle_list_parents).post(handlers::handle_create_parent),
        )
        .route(
            "/parents/{id}",
            get(handlers::handle_get_parent)
                .patch(handlers::handle_update_parent)
                .delete(handlers::handle_delete_parent),
        )
        .route(
            "/parents/count-by-occupation/{occupationId}",
            get(internal_handlers::handle_count_by_occupation),
        )
}
