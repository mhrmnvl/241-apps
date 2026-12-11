use axum::Router;
use axum::extract::{Path, State};
use axum::routing::{get, patch};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use utoipa::OpenApi;
use uuid::Uuid;

use super::domain::{NotificationDto, NotificationListMeta, NotificationsReadDto};
use super::use_cases;
use crate::shared::response::QueueResponse;
use crate::state::AdmissionState;

#[derive(OpenApi)]
#[openapi(
    paths(
        handle_get_my_notifications,
        handle_mark_all_notifications_read,
        handle_mark_notification_read
    ),
    components(schemas(NotificationDto, NotificationListMeta, NotificationsReadDto))
)]
pub(crate) struct NotificationsApi;

pub(super) fn router() -> Router<AdmissionState> {
    Router::new()
        .route(
            "/admissions/my-application/notifications",
            get(handle_get_my_notifications),
        )
        .route(
            "/admissions/notifications/read-all",
            patch(handle_mark_all_notifications_read),
        )
        .route(
            "/admissions/notifications/{id}/read",
            patch(handle_mark_notification_read),
        )
}

#[utoipa::path(
    get,
    path = "/admissions/my-application/notifications",
    tag = "Admission — Applicant",
    security(("bearerAuth" = [])),
    responses(
        (status = 200, body = QueueResponse<NotificationDto, NotificationListMeta>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_my_notifications(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
) -> Result<QueueResponse<NotificationDto, NotificationListMeta>, AppError> {
    assert_permissions(&user, &["admissions.apply"])?;
    let user_id = user.user_uuid()?;
    use_cases::get_my_notifications(&state.pool, user_id).await
}

#[utoipa::path(
    patch,
    path = "/admissions/notifications/read-all",
    tag = "Admission — Applicant",
    security(("bearerAuth" = [])),
    responses(
        (status = 200, body = ApiResponse<NotificationsReadDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_mark_all_notifications_read(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
) -> Result<ApiResponse<NotificationsReadDto>, AppError> {
    assert_permissions(&user, &["admissions.apply"])?;
    let user_id = user.user_uuid()?;
    Ok(ApiResponse::ok(
        use_cases::mark_all_read(&state.pool, user_id).await?,
    ))
}

#[utoipa::path(
    patch,
    path = "/admissions/notifications/{id}/read",
    tag = "Admission — Applicant",
    params(("id" = Uuid, Path, description = "Notification ID")),
    security(("bearerAuth" = [])),
    responses(
        (status = 200, body = ApiResponse<NotificationDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_mark_notification_read(
    user: AuthenticatedUser,
    State(state): State<AdmissionState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<NotificationDto>, AppError> {
    assert_permissions(&user, &["admissions.apply"])?;
    let user_id = user.user_uuid()?;
    Ok(ApiResponse::ok(
        use_cases::mark_one_read(&state.pool, user_id, id).await?,
    ))
}
