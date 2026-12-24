use axum::extract::{Query, State};
use platform_core::caller::Caller;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::response::ApiResponse;

use super::dto::SchoolHolidaysQuery;
use crate::modules::calendars::dtos::SchoolHolidayDto;
use crate::modules::calendars::use_cases::holidays;
use crate::state::AcademicState;

#[utoipa::path(
    get,
    path = "/academic-calendars/holidays",
    tag = "Academic Calendar",
    params(SchoolHolidaysQuery),
    responses(
        (status = 200, body = ApiResponse<Vec<SchoolHolidayDto>>),
        (status = 400, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_list_school_holidays(
    caller: Caller,
    State(state): State<AcademicState>,
    Query(query): Query<SchoolHolidaysQuery>,
) -> Result<ApiResponse<Vec<SchoolHolidayDto>>, AppError> {
    caller.assert_permissions(&["academic-calendars.read"])?;
    Ok(ApiResponse::ok(
        holidays::list(&state.pool, query.date_from, query.date_to).await?,
    ))
}
