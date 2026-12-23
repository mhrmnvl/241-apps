use axum::Json;
use axum::extract::{Multipart, Path, Query, State};
use platform_core::access_control::{assert_any_permission, assert_permissions};
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::pagination::{PaginationParams, SortOrder};
use platform_core::response::{ApiResponse, PaginatedResponse};
use uuid::Uuid;

use crate::modules::incidents::domain::{CreateIncidentInput, UpdateIncidentInput};
use crate::modules::incidents::http::dto::{
    ListIncidentsQuery, UploadEvidenceForm, parse_upload_evidence_form,
};
use crate::modules::incidents::use_cases::list::ListIncidentsFilter;
use crate::modules::incidents::use_cases::{
    IncidentDetailDto, IncidentDto, IncidentEvidenceDto, create, delete, delete_evidence, get,
    list, update, upload_evidence,
};
use crate::state::CounselingState;

#[utoipa::path(
    get,
    path = "/counseling-incidents",
    tag = "Counseling Incidents",
    params(ListIncidentsQuery),
    responses(
        (status = 200, body = PaginatedResponse<IncidentDto>),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_incidents(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Query(query): Query<ListIncidentsQuery>,
) -> Result<PaginatedResponse<IncidentDto>, AppError> {
    assert_permissions(&user, &["counseling-incidents.read"])?;
    let page = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .validated()?;
    let filter = ListIncidentsFilter {
        kind: query.kind,
        student_id: query.student_id,
        classroom_id: query.classroom_id,
        semester_id: query.semester_id,
        severity: query.severity,
        status: query.status,
        date_from: query.date_from,
        date_to: query.date_to,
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
    path = "/counseling-incidents/{id}",
    tag = "Counseling Incidents",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<IncidentDetailDto>),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_get_incident(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<IncidentDetailDto>, AppError> {
    assert_permissions(&user, &["counseling-incidents.read"])?;
    Ok(ApiResponse::ok(get::execute(&state, id).await?))
}

#[utoipa::path(
    post,
    path = "/counseling-incidents",
    tag = "Counseling Incidents",
    request_body = CreateIncidentInput,
    responses(
        (status = 201, body = ApiResponse<IncidentDetailDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_create_incident(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Json(input): Json<CreateIncidentInput>,
) -> Result<ApiResponse<IncidentDetailDto>, AppError> {
    assert_permissions(&user, &["counseling-incidents.create"])?;
    let actor_uuid = user.user_uuid()?;
    let created = create::execute(&state, &user.user_id, actor_uuid, input).await?;
    Ok(ApiResponse::created(created))
}

#[utoipa::path(
    patch,
    path = "/counseling-incidents/{id}",
    tag = "Counseling Incidents",
    params(("id" = Uuid, Path)),
    request_body = UpdateIncidentInput,
    responses(
        (status = 200, body = ApiResponse<IncidentDetailDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_update_incident(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateIncidentInput>,
) -> Result<ApiResponse<IncidentDetailDto>, AppError> {
    assert_permissions(&user, &["counseling-incidents.update"])?;
    let updated = update::execute(&state, &user.user_id, id, input).await?;
    Ok(ApiResponse::ok(updated))
}

#[utoipa::path(
    delete,
    path = "/counseling-incidents/{id}",
    tag = "Counseling Incidents",
    params(("id" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<bool>),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_incident(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Path(id): Path<Uuid>,
) -> Result<ApiResponse<bool>, AppError> {
    assert_permissions(&user, &["counseling-incidents.delete"])?;
    delete::execute(&state, &user.user_id, id).await?;
    Ok(ApiResponse::ok(true))
}

#[utoipa::path(
    post,
    path = "/counseling-incidents/{id}/evidences",
    tag = "Counseling Incidents",
    params(("id" = Uuid, Path)),
    request_body(content = UploadEvidenceForm, content_type = "multipart/form-data"),
    responses(
        (status = 201, body = ApiResponse<IncidentEvidenceDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_upload_incident_evidence(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Path(id): Path<Uuid>,
    multipart: Multipart,
) -> Result<ApiResponse<IncidentEvidenceDto>, AppError> {
    assert_any_permission(
        &user,
        &["counseling-incidents.create", "counseling-incidents.update"],
    )?;
    let actor_uuid = user.user_uuid()?;
    let cmd = parse_upload_evidence_form(multipart).await?;
    let created = upload_evidence::execute(&state, &user.user_id, actor_uuid, id, cmd).await?;
    Ok(ApiResponse::created(created))
}

#[utoipa::path(
    delete,
    path = "/counseling-incidents/{id}/evidences/{evidenceId}",
    tag = "Counseling Incidents",
    params(("id" = Uuid, Path), ("evidenceId" = Uuid, Path)),
    responses(
        (status = 200, body = ApiResponse<bool>),
        (status = 403, body = ErrorEnvelope),
        (status = 404, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_delete_incident_evidence(
    user: AuthenticatedUser,
    State(state): State<CounselingState>,
    Path((id, evidence_id)): Path<(Uuid, Uuid)>,
) -> Result<ApiResponse<bool>, AppError> {
    assert_any_permission(
        &user,
        &["counseling-incidents.update", "counseling-incidents.delete"],
    )?;
    delete_evidence::execute(&state, &user.user_id, id, evidence_id).await?;
    Ok(ApiResponse::ok(true))
}
