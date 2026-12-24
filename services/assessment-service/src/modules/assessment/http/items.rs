use axum::Json;
use axum::extract::{Path, RawQuery, State};
use axum::http::StatusCode;
use platform_core::access_control::assert_permissions;
use platform_core::audit_log::audit;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::pagination::PaginationParams;
use platform_core::patch::PatchBody;
use platform_core::response::{ApiResponse, PaginatedResponse};
use serde_json::json;
use uuid::Uuid;

use super::dtos::{CreateAssessmentItemRequest, UpdateAssessmentItemRequest};
use super::query::{AssessmentItemQuery, parse_item_query};
use crate::modules::assessment::models_items::AssessmentItemDto;
use crate::modules::assessment::use_cases::items::{self, CreateItemCmd, UpdateItemCmd};
use crate::state::AssessmentState;

#[utoipa::path(
    get,
    path = "/assessment-items",
    tag = "Assessment Items",
    params(AssessmentItemQuery),
    responses(
        (status = 200, body = PaginatedResponse<AssessmentItemDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_items(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    RawQuery(raw_query): RawQuery,
) -> Result<PaginatedResponse<AssessmentItemDto>, AppError> {
    assert_permissions(&user, &["assessment-items.read"])?;
    let query = parse_item_query(raw_query.as_deref())?;
    let page = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .validated()?;
    let ta_ids = query.teaching_assignment_ids.unwrap_or_default();
    let (data, total) = items::list_items(
        &state,
        query.teaching_assignment_id,
        &ta_ids,
        query.assessment_type,
        page,
    )
    .await?;
    Ok(PaginatedResponse::new(data, total, page.page, page.limit))
}

#[utoipa::path(
    get,
    path = "/assessment-items/{id}",
    tag = "Assessment Items",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<AssessmentItemDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_item(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<AssessmentItemDto>, AppError> {
    assert_permissions(&user, &["assessment-items.read"])?;
    Ok(ApiResponse::ok(items::get_item(&state, id).await?))
}

#[utoipa::path(
    post,
    path = "/assessment-items",
    tag = "Assessment Items",
    request_body = CreateAssessmentItemRequest,
    responses(
        (status = 201, body = ApiResponse<AssessmentItemDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_item(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Json(body): Json<CreateAssessmentItemRequest>,
) -> Result<ApiResponse<AssessmentItemDto>, AppError> {
    assert_permissions(&user, &["assessment-items.create"])?;
    let item = items::create_item(
        &state,
        &user,
        CreateItemCmd {
            teaching_assignment_id: body.teaching_assignment_id,
            name: body.name,
            assessment_type: body.assessment_type,
            weight: body.weight,
            max_score: body.max_score,
            material: body.material,
            kktp: body.kktp,
            assessment_date: body.assessment_date,
        },
    )
    .await?;
    audit(
        state.audit_log.as_ref(),
        Some(user.user_id),
        "assessment-items.create",
        Some(item.id.to_string()),
        None,
    )
    .await;
    Ok(ApiResponse::created(item))
}

#[utoipa::path(
    patch,
    path = "/assessment-items/{id}",
    tag = "Assessment Items",
    params(("id" = Uuid, Path)),
    request_body = UpdateAssessmentItemRequest,
    responses(
        (status = 200, body = ApiResponse<AssessmentItemDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_item(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Path(id): Path<Uuid>,
    PatchBody {
        input: body,
        fields,
    }: PatchBody<UpdateAssessmentItemRequest>,
) -> Result<ApiResponse<AssessmentItemDto>, AppError> {
    assert_permissions(&user, &["assessment-items.update"])?;
    let item = items::update_item(
        &state,
        &user,
        id,
        UpdateItemCmd {
            name: body.name,
            assessment_type: body.assessment_type,
            weight: body.weight,
            max_score: body.max_score,
            material: body.material,
            kktp: body.kktp,
            assessment_date: body.assessment_date,
        },
    )
    .await?;
    audit(
        state.audit_log.as_ref(),
        Some(user.user_id),
        "assessment-items.update",
        Some(id.to_string()),
        Some(json!({ "fields": fields })),
    )
    .await;
    Ok(ApiResponse::ok(item))
}

#[utoipa::path(
    delete,
    path = "/assessment-items/{id}",
    tag = "Assessment Items",
    params(("id" = Uuid, Path)),
    responses(
        (status = 204, description = "Deleted"),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_item(
    user: AuthenticatedUser,
    State(state): State<AssessmentState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &["assessment-items.delete"])?;
    items::delete_item(&state, &user, id).await?;
    audit(
        state.audit_log.as_ref(),
        Some(user.user_id),
        "assessment-items.delete",
        Some(id.to_string()),
        None,
    )
    .await;
    Ok(StatusCode::NO_CONTENT)
}
