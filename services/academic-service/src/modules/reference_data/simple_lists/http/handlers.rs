use axum::Json;
use axum::extract::{Extension, Path, Query, State};
use axum::http::StatusCode;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use platform_core::provisioning::ProvisioningToken;
use platform_core::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use super::dto::SimpleListQuery;
use crate::modules::reference_data::simple_lists::domain::{
    CreateSimpleListRequest, SimpleListIdsRequest, SimpleListItemDto, SimpleListSummaryDto,
    UpdateSimpleListRequest,
};
use crate::modules::reference_data::simple_lists::kind::SimpleListKind;
use crate::modules::reference_data::simple_lists::use_cases;
use crate::state::AcademicState;

pub(super) async fn handle_list(
    user: AuthenticatedUser,
    Extension(kind): Extension<SimpleListKind>,
    State(state): State<AcademicState>,
    Query(query): Query<SimpleListQuery>,
) -> Result<PaginatedResponse<SimpleListItemDto>, AppError> {
    assert_permissions(&user, &[kind.read_permission()])?;
    let page = query.normalized_pagination()?;
    let res = use_cases::list_paged(
        &state.pool,
        kind,
        query.search.as_deref(),
        query.is_active,
        page,
    )
    .await?;
    Ok(PaginatedResponse::new(
        res.items, res.total, page.page, page.limit,
    ))
}

pub(super) async fn handle_get(
    user: AuthenticatedUser,
    Extension(kind): Extension<SimpleListKind>,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<SimpleListItemDto>, AppError> {
    assert_permissions(&user, &[kind.read_permission()])?;
    Ok(ApiResponse::ok(
        use_cases::get_by_id(&state.pool, kind, id).await?,
    ))
}

pub(super) async fn handle_create(
    user: AuthenticatedUser,
    Extension(kind): Extension<SimpleListKind>,
    State(state): State<AcademicState>,
    Json(input): Json<CreateSimpleListRequest>,
) -> Result<ApiResponse<SimpleListItemDto>, AppError> {
    assert_permissions(&user, &[kind.create_permission()])?;
    Ok(ApiResponse::created(
        use_cases::create(&state.pool, kind, input).await?,
    ))
}

pub(super) async fn handle_update(
    user: AuthenticatedUser,
    Extension(kind): Extension<SimpleListKind>,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateSimpleListRequest>,
) -> Result<ApiResponse<SimpleListItemDto>, AppError> {
    assert_permissions(&user, &[kind.update_permission()])?;
    Ok(ApiResponse::ok(
        use_cases::update(&state.pool, kind, id, input).await?,
    ))
}

pub(super) async fn handle_delete(
    user: AuthenticatedUser,
    Extension(kind): Extension<SimpleListKind>,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    assert_permissions(&user, &[kind.delete_permission()])?;
    use_cases::remove(&state, kind, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub(super) async fn handle_active(
    _token: ProvisioningToken,
    Extension(kind): Extension<SimpleListKind>,
    State(state): State<AcademicState>,
) -> Result<ApiResponse<Vec<SimpleListSummaryDto>>, AppError> {
    Ok(ApiResponse::ok(
        use_cases::list_active(&state.pool, kind).await?,
    ))
}

pub(super) async fn handle_summary(
    _token: ProvisioningToken,
    Extension(kind): Extension<SimpleListKind>,
    State(state): State<AcademicState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<Option<SimpleListSummaryDto>>, AppError> {
    Ok(ApiResponse::ok(
        use_cases::summary(&state.pool, kind, id).await?,
    ))
}

pub(super) async fn handle_by_ids(
    _token: ProvisioningToken,
    Extension(kind): Extension<SimpleListKind>,
    State(state): State<AcademicState>,
    Json(body): Json<SimpleListIdsRequest>,
) -> Result<ApiResponse<Vec<SimpleListSummaryDto>>, AppError> {
    Ok(ApiResponse::ok(
        use_cases::by_ids(&state.pool, kind, &body.ids).await?,
    ))
}
