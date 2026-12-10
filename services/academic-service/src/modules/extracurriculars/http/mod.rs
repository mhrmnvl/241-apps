mod dto;
mod handlers;
mod internal;

use axum::Router;
use axum::routing::{get, patch};
use utoipa::OpenApi;

use crate::modules::extracurriculars::domain::{
    ExtracurricularDto, ExtracurricularRosterDto, ExtracurricularScheduleDto,
    SaveExtracurricularInput, SaveExtracurricularMembersInput, SaveExtracurricularScheduleInput,
};
use crate::state::AcademicState;

#[derive(OpenApi)]
#[openapi(
    paths(
        internal::handle_rosters,
        handlers::handle_list_extracurriculars,
        handlers::handle_create_extracurricular,
        handlers::handle_update_extracurricular,
        handlers::handle_delete_extracurricular,
        handlers::handle_list_members,
        handlers::handle_put_members,
    ),
    components(schemas(
        SaveExtracurricularScheduleInput,
        SaveExtracurricularInput,
        SaveExtracurricularMembersInput,
        ExtracurricularScheduleDto,
        ExtracurricularDto,
        ExtracurricularRosterDto,
    ))
)]
pub(crate) struct ExtracurricularsApi;

pub(crate) fn router() -> Router<AcademicState> {
    Router::new()
        .route("/extracurriculars/rosters", get(internal::handle_rosters))
        .route(
            "/extracurriculars",
            get(handlers::handle_list_extracurriculars)
                .post(handlers::handle_create_extracurricular),
        )
        .route(
            "/extracurriculars/{id}",
            patch(handlers::handle_update_extracurricular)
                .delete(handlers::handle_delete_extracurricular),
        )
        .route(
            "/extracurriculars/{id}/members",
            get(handlers::handle_list_members).put(handlers::handle_put_members),
        )
}
