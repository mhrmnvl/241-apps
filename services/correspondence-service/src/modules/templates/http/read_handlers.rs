use axum::extract::{Path, Query, State};
use platform_core::access_control::assert_any_permission;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;
use serde::Deserialize;
use utoipa::IntoParams;
use uuid::Uuid;

use crate::modules::categories::domain::LetterLayoutType;
use crate::modules::templates::domain::{LetterTemplate, ListTemplatesFilter};
use crate::modules::templates::use_cases::{get_template, list_templates};
use crate::state::CorrespondenceState;

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListTemplatesQuery {
    pub category_id: Option<Uuid>,
    pub layout_type: Option<LetterLayoutType>,
    pub include_inactive: Option<bool>,
    pub search: Option<String>,
}

#[utoipa::path(
    get,
    path = "/correspondence/templates",
    tag = "Correspondence Templates",
    params(ListTemplatesQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<LetterTemplate>>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_templates(
    user: AuthenticatedUser,
    State(state): State<CorrespondenceState>,
    Query(query): Query<ListTemplatesQuery>,
) -> Result<ApiResponse<Vec<LetterTemplate>>, AppError> {
    assert_any_permission(
        &user,
        &[
            "correspondence-categories.read",
            "correspondence-letters.read",
        ],
    )?;
    let filter = ListTemplatesFilter {
        category_id: query.category_id,
        layout_type: query.layout_type,
        include_inactive: query.include_inactive.unwrap_or(false),
        search: query.search,
    };
    let templates = list_templates::execute(&state, filter).await?;
    Ok(ApiResponse::ok(templates))
}

#[utoipa::path(
    get,
    path = "/correspondence/templates/{id}",
    tag = "Correspondence Templates",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<LetterTemplate>),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_template(
    user: AuthenticatedUser,
    State(state): State<CorrespondenceState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<LetterTemplate>, AppError> {
    assert_any_permission(
        &user,
        &[
            "correspondence-categories.read",
            "correspondence-letters.read",
        ],
    )?;
    let template = get_template::execute(&state, id).await?;
    Ok(ApiResponse::ok(template))
}
