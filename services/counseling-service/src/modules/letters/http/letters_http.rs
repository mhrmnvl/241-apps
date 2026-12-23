use axum::Json;
use axum::extract::{Path, Query, State};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::pagination::{PaginationParams, SortOrder};
use platform_core::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use crate::modules::letters::domain::{CreateLetterInput, UpdateLetterInput};
use crate::modules::letters::http::dto::ListLettersQuery;
use crate::modules::letters::use_cases::list::ListLettersFilter;
use crate::modules::letters::use_cases::{
    LetterDetailDto, LetterSummaryDto, create, delete, get, list, update,
};
use crate::state::CounselingState;

#[utoipa::path(
    get,
    path = "/counseling-letters",
    tag = "Counseling Letters",
    params(ListLettersQuery),
    responses(
        (status = 200, body = PaginatedResponse<LetterSummaryDto>),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_letters(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Query(query): Query<ListLettersQuery>,
) -> Result<PaginatedResponse<LetterSummaryDto>, AppError> {
    assert_permissions(&user, &["counseling-letters.read"])?;
    let page = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .validated()?;
    let filter = ListLettersFilter {
        letter_type: query.letter_type,
        status: query.status,
        student_id: query.student_id,
        semester_id: query.semester_id,
        letter_year: query.letter_year,
        activity_id: query.activity_id,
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
    get,
    path = "/counseling-letters/{id}",
    tag = "Counseling Letters",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<LetterDetailDto>),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_letter(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<LetterDetailDto>, AppError> {
    assert_permissions(&user, &["counseling-letters.read"])?;
    Ok(ApiResponse::ok(get::execute(&state, id).await?))
}

#[utoipa::path(
    post,
    path = "/counseling-letters",
    tag = "Counseling Letters",
    request_body = CreateLetterInput,
    responses(
        (status = 201, body = ApiResponse<LetterDetailDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_letter(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Json(input): Json<CreateLetterInput>,
) -> Result<ApiResponse<LetterDetailDto>, AppError> {
    assert_permissions(&user, &["counseling-letters.create"])?;
    let actor_uuid = user.user_uuid()?;
    let created = create::execute(&state, &user.user_id, actor_uuid, input).await?;
    Ok(ApiResponse::created(created))
}

#[utoipa::path(
    patch,
    path = "/counseling-letters/{id}",
    tag = "Counseling Letters",
    params(("id" = Uuid, Path)),
    request_body = UpdateLetterInput,
    responses(
        (status = 200, body = ApiResponse<LetterDetailDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_letter(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateLetterInput>,
) -> Result<ApiResponse<LetterDetailDto>, AppError> {
    assert_permissions(&user, &["counseling-letters.update"])?;
    let actor_uuid = user.user_uuid()?;
    let updated = update::execute(&state, &user.user_id, actor_uuid, id, input).await?;
    Ok(ApiResponse::ok(updated))
}

#[utoipa::path(
    delete,
    path = "/counseling-letters/{id}",
    tag = "Counseling Letters",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<bool>),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope),
        (status = 409, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_letter(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<bool>, AppError> {
    assert_permissions(&user, &["counseling-letters.delete"])?;
    let actor_uuid = user.user_uuid()?;
    delete::execute(&state, &user.user_id, actor_uuid, id).await?;
    Ok(ApiResponse::ok(true))
}
