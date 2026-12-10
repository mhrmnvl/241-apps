use axum::Router;
use axum::extract::{Path, Query, State};
use axum::routing::{get, post};
use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::provisioning::ProvisioningToken;
use platform_core::response::ApiResponse;
use serde::Deserialize;
use utoipa::IntoParams;

use super::domain::{AttendancePeriodDto, PeriodClosedDto};
use super::use_cases;
use crate::shared::error::{PeriodIncompleteEnvelope, PresenceHttpError};
use crate::state::PresenceState;

#[derive(Debug, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListPeriodsQuery {
    pub year: Option<i32>,
}

pub(super) fn router() -> Router<PresenceState> {
    Router::new()
        .route("/presence/periods", get(handle_list_periods))
        .route(
            "/presence/periods/{year}/{month}/close",
            post(handle_close_period),
        )
        .route(
            "/presence/periods/{year}/{month}/closed",
            get(handle_is_period_closed),
        )
}

#[utoipa::path(
    get,
    path = "/presence/periods",
    tag = "Attendance Periods",
    params(ListPeriodsQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<AttendancePeriodDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_periods(
    user: AuthenticatedUser,
    State(state): State<PresenceState>,
    Query(query): Query<ListPeriodsQuery>,
) -> Result<ApiResponse<Vec<AttendancePeriodDto>>, AppError> {
    assert_permissions(&user, &["presence-records.read"])?;
    Ok(ApiResponse::ok(
        use_cases::list(&state.pool, query.year).await?,
    ))
}

#[utoipa::path(
    post,
    path = "/presence/periods/{year}/{month}/close",
    tag = "Attendance Periods",
    params(("year" = i32, Path), ("month" = i32, Path)),
    responses(
        (status = 200, body = ApiResponse<AttendancePeriodDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 409, body = PeriodIncompleteEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_close_period(
    user: AuthenticatedUser,
    State(state): State<PresenceState>,
    Path((year, month)): Path<(i32, i32)>,
) -> Result<ApiResponse<AttendancePeriodDto>, PresenceHttpError> {
    assert_permissions(&user, &["presence-periods.close"])?;
    let actor_id = user.user_uuid()?;
    Ok(ApiResponse::ok(
        use_cases::close(&state, actor_id, year, month).await?,
    ))
}

#[utoipa::path(
    get,
    path = "/presence/periods/{year}/{month}/closed",
    tag = "Attendance Periods",
    params(("year" = i32, Path), ("month" = i32, Path)),
    responses(
        (status = 200, body = ApiResponse<PeriodClosedDto>),
        (status = 400, body = ErrorEnvelope),
        (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_is_period_closed(
    _token: ProvisioningToken,
    State(state): State<PresenceState>,
    Path((year, month)): Path<(i32, i32)>,
) -> Result<ApiResponse<PeriodClosedDto>, AppError> {
    Ok(ApiResponse::ok(
        use_cases::is_closed_checked(&state.pool, year, month).await?,
    ))
}
