use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use utoipa::OpenApi;
use uuid::Uuid;

use super::dto::{
    AnnouncementDto, AnnouncementWaveDto, CreateAnnouncementRequest, ListAnnouncementsQuery,
    UpdateAnnouncementRequest,
};
use super::use_cases;
use crate::shared::response::{PageMeta, QueueResponse};
use crate::state::AdmissionState;

#[derive(OpenApi)]
#[openapi(
    paths(
        handle_list_published_announcements,
        handle_list_manage_announcements,
        handle_create_announcement,
        handle_update_announcement,
        handle_publish_announcement,
        handle_delete_announcement
    ),
    components(schemas(
        AnnouncementWaveDto,
        AnnouncementDto,
        CreateAnnouncementRequest,
        UpdateAnnouncementRequest,
        PageMeta
    ))
)]
pub(crate) struct AnnouncementsApi;

pub(super) fn router() -> Router<AdmissionState> {
    Router::new()
        .route(
            "/admissions/announcements",
            get(handle_list_published_announcements),
        )
        .route(
            "/admissions/manage-announcements",
            get(handle_list_manage_announcements).post(handle_create_announcement),
        )
        .route(
            "/admissions/manage-announcements/{id}",
            patch(handle_update_announcement).delete(handle_delete_announcement),
        )
}

pub(super) fn bulk_router() -> Router<AdmissionState> {
    Router::new().route(
        "/admissions/manage-announcements/{id}/publish",
        post(handle_publish_announcement),
    )
}

#[utoipa::path(
    get,
    path = "/admissions/announcements",
    tag = "Admission — Applicant",
    security(("bearerAuth" = [])),
    responses(
        (status = 200, body = ApiResponse<Vec<AnnouncementDto>>),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_published_announcements(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
) -> Result<ApiResponse<Vec<AnnouncementDto>>, AppError> {
    let user_id = user.user_uuid()?;
    Ok(ApiResponse::ok(
        use_cases::list_published::execute(&state, user_id).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/admissions/manage-announcements",
    tag = "Admission — Announcements",
    params(ListAnnouncementsQuery),
    security(("bearerAuth" = [])),
    responses(
        (status = 200, body = QueueResponse<AnnouncementDto, PageMeta>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_manage_announcements(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Query(query): Query<ListAnnouncementsQuery>,
) -> Result<QueueResponse<AnnouncementDto, PageMeta>, AppError> {
    assert_permissions(&user, &["admission-announcements.read"])?;
    use_cases::list_admin::execute(&state, query).await
}

#[utoipa::path(
    post,
    path = "/admissions/manage-announcements",
    tag = "Admission — Announcements",
    request_body = CreateAnnouncementRequest,
    security(("bearerAuth" = [])),
    responses(
        (status = 201, body = ApiResponse<AnnouncementDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_announcement(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Json(body): Json<CreateAnnouncementRequest>,
) -> Result<ApiResponse<AnnouncementDto>, AppError> {
    assert_permissions(&user, &["admission-announcements.create"])?;
    let actor_id = user.user_uuid()?;
    Ok(ApiResponse::created(
        use_cases::create::execute(&state, actor_id, body).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/admissions/manage-announcements/{id}",
    tag = "Admission — Announcements",
    params(("id" = Uuid, Path, description = "Announcement ID")),
    request_body = UpdateAnnouncementRequest,
    security(("bearerAuth" = [])),
    responses(
        (status = 200, body = ApiResponse<AnnouncementDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_announcement(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateAnnouncementRequest>,
) -> Result<ApiResponse<AnnouncementDto>, AppError> {
    assert_permissions(&user, &["admission-announcements.update"])?;
    let actor_id = user.user_uuid()?;
    Ok(ApiResponse::ok(
        use_cases::update::execute(&state, actor_id, id, body).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/admissions/manage-announcements/{id}/publish",
    tag = "Admission — Announcements",
    params(("id" = Uuid, Path, description = "Announcement ID")),
    security(("bearerAuth" = [])),
    responses(
        (status = 201, body = ApiResponse<AnnouncementDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_publish_announcement(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<AnnouncementDto>, AppError> {
    assert_permissions(&user, &["admission-announcements.update"])?;
    let actor_id = user.user_uuid()?;
    Ok(ApiResponse::created(
        use_cases::publish::execute(&state, actor_id, id).await?,
    ))
}

#[utoipa::path(
    delete,
    path = "/admissions/manage-announcements/{id}",
    tag = "Admission — Announcements",
    params(("id" = Uuid, Path, description = "Announcement ID")),
    security(("bearerAuth" = [])),
    responses(
        (status = 204, description = "Announcement deleted"),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_announcement(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["admission-announcements.delete"])?;
    let actor_id = user.user_uuid()?;
    use_cases::delete::execute(&state, actor_id, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
