use axum::Json;
use axum::extract::{Multipart, Path, Query, State};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::pagination::{PaginationParams, SortOrder};
use platform_core::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use crate::modules::activities::domain::{CreateActivityInput, UpdateActivityInput};
use crate::modules::activities::http::dto::{
    ListActivitiesQuery, UploadActivityDocumentForm, parse_upload_activity_document_form,
};
use crate::modules::activities::repo::ListActivitiesFilter;
use crate::modules::activities::use_cases::{
    ActivityDetailDto, ActivityDocumentDto, ActivityDto, create, delete, documents, get, list,
    update,
};
use crate::state::CounselingState;

#[utoipa::path(
    get, path = "/counseling-activities", tag = "Counseling Activities",
    params(ListActivitiesQuery),
    responses(
        (status = 200, body = PaginatedResponse<ActivityDto>),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_activities(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Query(query): Query<ListActivitiesQuery>,
) -> Result<PaginatedResponse<ActivityDto>, AppError> {
    assert_permissions(&user, &["counseling-activities.read"])?;
    let page = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .validated()?;
    let filter = ListActivitiesFilter {
        category: query.category,
        semester_id: query.semester_id,
        status: query.status,
        search: query.search,
        sort_by: query.sort_by.unwrap_or_default(),
        sort_order: query.sort_order.unwrap_or(SortOrder::Desc),
    };
    let res = list::execute(&state, &filter, page).await?;
    Ok(PaginatedResponse::new(
        res.items, res.total, page.page, page.limit,
    ))
}

#[utoipa::path(
    get, path = "/counseling-activities/{id}", tag = "Counseling Activities",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<ActivityDetailDto>),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_activity(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<ActivityDetailDto>, AppError> {
    assert_permissions(&user, &["counseling-activities.read"])?;
    Ok(ApiResponse::ok(get::execute(&state, id).await?))
}

#[utoipa::path(
    post, path = "/counseling-activities", tag = "Counseling Activities",
    request_body = CreateActivityInput,
    responses(
        (status = 201, body = ApiResponse<ActivityDetailDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_activity(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Json(input): Json<CreateActivityInput>,
) -> Result<ApiResponse<ActivityDetailDto>, AppError> {
    assert_permissions(&user, &["counseling-activities.manage"])?;
    let actor_uuid = user.user_uuid()?;
    let created = create::execute(&state, &user.user_id, actor_uuid, input).await?;
    Ok(ApiResponse::created(created))
}

#[utoipa::path(
    patch, path = "/counseling-activities/{id}", tag = "Counseling Activities",
    params(("id" = Uuid, Path)), request_body = UpdateActivityInput,
    responses(
        (status = 200, body = ApiResponse<ActivityDetailDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_activity(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateActivityInput>,
) -> Result<ApiResponse<ActivityDetailDto>, AppError> {
    assert_permissions(&user, &["counseling-activities.manage"])?;
    let actor_uuid = user.user_uuid()?;
    let updated = update::execute(&state, &user.user_id, actor_uuid, id, input).await?;
    Ok(ApiResponse::ok(updated))
}

#[utoipa::path(
    delete, path = "/counseling-activities/{id}", tag = "Counseling Activities",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<bool>),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_activity(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<bool>, AppError> {
    assert_permissions(&user, &["counseling-activities.manage"])?;
    let actor_uuid = user.user_uuid()?;
    delete::execute(&state, &user.user_id, actor_uuid, id).await?;
    Ok(ApiResponse::ok(true))
}

#[utoipa::path(
    post, path = "/counseling-activities/{id}/documents", tag = "Counseling Activities",
    params(("id" = Uuid, Path)),
    request_body(content = UploadActivityDocumentForm, content_type = "multipart/form-data"),
    responses(
        (status = 201, body = ApiResponse<ActivityDocumentDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_upload_activity_document(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Path(id): Path<Uuid>,
    multipart: Multipart,
) -> Result<ApiResponse<ActivityDocumentDto>, AppError> {
    assert_permissions(&user, &["counseling-activities.manage"])?;
    let actor_uuid = user.user_uuid()?;
    let cmd = parse_upload_activity_document_form(multipart).await?;
    let created = documents::upload(&state, &user.user_id, actor_uuid, id, cmd).await?;
    Ok(ApiResponse::created(created))
}

#[utoipa::path(
    delete, path = "/counseling-activities/{id}/documents/{docId}", tag = "Counseling Activities",
    params(("id" = Uuid, Path), ("docId" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<bool>),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_activity_document(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Path((id, doc_id)): Path<(Uuid, Uuid)>,
) -> Result<ApiResponse<bool>, AppError> {
    assert_permissions(&user, &["counseling-activities.manage"])?;
    documents::delete(&state, &user.user_id, id, doc_id).await?;
    Ok(ApiResponse::ok(true))
}
