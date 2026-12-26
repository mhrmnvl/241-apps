use axum::extract::{Query, State};
use service_kit::caller::Caller;
use service_kit::error::AppError;
use service_kit::response::ApiResponse;

use super::dto::SchoolHolidaysQuery;
use crate::modules::calendars::dto::SchoolHolidayDto;
use crate::modules::calendars::use_cases::holidays;
use crate::state::AcademicState;

#[utoipa::path(
    get,
    path = "/academic-calendars/holidays",
    tag = "Academic Calendar",
    params(SchoolHolidaysQuery),
    security(("bearerAuth" = []), ("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<Vec<SchoolHolidayDto>>),
    )
)]
pub(crate) async fn handle_list_school_holidays(
    caller: Caller,
    State(state): State<AcademicState>,
    Query(query): Query<SchoolHolidaysQuery>,
) -> Result<ApiResponse<Vec<SchoolHolidayDto>>, AppError> {
    caller.assert_permissions(&["academic-calendars.read"])?;
    Ok(ApiResponse::ok(
        holidays::list(&state.pool, query.from_date, query.to_date).await?,
    ))
}
