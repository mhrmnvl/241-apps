use axum::Router;
use axum::extract::{Path, Query, State};
use axum::routing::get;
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use platform_core::response::{ApiResponse, PaginatedResponse};

use crate::modules::reference_data::domain::{
    BloodTypeResponseDto, ReferenceListQuery, RegionNodeResponseDto, ReligionResponseDto,
};
use crate::modules::reference_data::use_cases::{list_blood_types, list_regions, list_religions};
use crate::state::IdentityState;

pub fn router() -> Router<IdentityState> {
    Router::new()
        .route("/religions", get(get_religions))
        .route("/blood-types", get(get_blood_types))
        .route("/regions/provinces", get(get_provinces))
        .route("/regions/{code}/children", get(get_region_children))
}

#[utoipa::path(
    get,
    path = "/religions",
    tag = "Religions",
    security(("bearer_auth" = [])),
    params(ReferenceListQuery),
    responses((status = 200, body = PaginatedResponse<ReligionResponseDto>), (status = 401), (status = 403))
)]
pub async fn get_religions(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    Query(query): Query<ReferenceListQuery>,
) -> Result<PaginatedResponse<ReligionResponseDto>, AppError> {
    assert_permissions(&user, &["religions.read"])?;
    let (items, total) = list_religions::execute(&state.pool, &query).await?;
    Ok(PaginatedResponse::new(
        items,
        total,
        query.normalized_page(),
        query.normalized_limit(),
    ))
}

#[utoipa::path(
    get,
    path = "/blood-types",
    tag = "Blood Types",
    security(("bearer_auth" = [])),
    params(ReferenceListQuery),
    responses((status = 200, body = PaginatedResponse<BloodTypeResponseDto>), (status = 401), (status = 403))
)]
pub async fn get_blood_types(
    State(state): State<IdentityState>,
    user: AuthenticatedUser,
    Query(query): Query<ReferenceListQuery>,
) -> Result<PaginatedResponse<BloodTypeResponseDto>, AppError> {
    assert_permissions(&user, &["blood-types.read"])?;
    let (items, total) = list_blood_types::execute(&state.pool, &query).await?;
    Ok(PaginatedResponse::new(
        items,
        total,
        query.normalized_page(),
        query.normalized_limit(),
    ))
}

#[utoipa::path(
    get,
    path = "/regions/provinces",
    tag = "Regions",
    security(("bearer_auth" = [])),
    responses((status = 200, body = ApiResponse<Vec<RegionNodeResponseDto>>), (status = 401))
)]
pub async fn get_provinces(
    State(state): State<IdentityState>,
    _user: AuthenticatedUser,
) -> Result<ApiResponse<Vec<RegionNodeResponseDto>>, AppError> {
    Ok(ApiResponse::ok(list_regions::provinces(&state.pool).await?))
}

#[utoipa::path(
    get,
    path = "/regions/{code}/children",
    tag = "Regions",
    security(("bearer_auth" = [])),
    params(("code" = String, Path, description = "Parent Kemendagri region code")),
    responses((status = 200, body = ApiResponse<Vec<RegionNodeResponseDto>>), (status = 401))
)]
pub async fn get_region_children(
    State(state): State<IdentityState>,
    _user: AuthenticatedUser,
    Path(code): Path<String>,
) -> Result<ApiResponse<Vec<RegionNodeResponseDto>>, AppError> {
    Ok(ApiResponse::ok(
        list_regions::children(&state.pool, &code).await?,
    ))
}
