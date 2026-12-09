pub(crate) mod dto;
pub(crate) mod handlers;

use axum::Router;
use axum::routing::{delete, get, post};
use utoipa::OpenApi;

use crate::modules::activities::domain::{
    ActivityCategory, ActivityDocType, ActivitySortBy, ActivityStatus, CreateActivityInput,
    UpdateActivityInput,
};
use crate::modules::activities::http::dto::UploadActivityDocumentForm;
use crate::modules::activities::http::handlers::{
    handle_create_activity, handle_delete_activity, handle_delete_activity_document,
    handle_get_activity, handle_list_activities, handle_update_activity,
    handle_upload_activity_document,
};
use crate::modules::activities::use_cases::{
    ActivityDetailDto, ActivityDocumentDto, ActivityDto, ActivityLinkedLetterDto,
};
use crate::state::CounselingState;

#[derive(OpenApi)]
#[openapi(
    paths(
        handlers::handle_list_activities,
        handlers::handle_get_activity,
        handlers::handle_create_activity,
        handlers::handle_update_activity,
        handlers::handle_delete_activity,
        handlers::handle_upload_activity_document,
        handlers::handle_delete_activity_document,
    ),
    components(schemas(
        ActivityCategory,
        ActivityStatus,
        ActivityDocType,
        ActivitySortBy,
        ActivityDto,
        ActivityDocumentDto,
        ActivityLinkedLetterDto,
        ActivityDetailDto,
        CreateActivityInput,
        UpdateActivityInput,
        UploadActivityDocumentForm,
    ))
)]
pub(crate) struct ActivitiesApi;

pub(crate) fn router() -> Router<CounselingState> {
    Router::new()
        .route(
            "/counseling-activities",
            get(handle_list_activities).post(handle_create_activity),
        )
        .route(
            "/counseling-activities/{id}",
            get(handle_get_activity)
                .patch(handle_update_activity)
                .delete(handle_delete_activity),
        )
        .route(
            "/counseling-activities/{id}/documents/{docId}",
            delete(handle_delete_activity_document),
        )
}

pub(crate) fn upload_router() -> Router<CounselingState> {
    Router::new().route(
        "/counseling-activities/{id}/documents",
        post(handle_upload_activity_document),
    )
}
