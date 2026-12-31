use axum::extract::State;
use service_kit::error::AppError;
use service_kit::response::ApiResponse;

use super::super::domain::EmployeeMessageDto;
use super::super::use_cases;
use crate::state::PortalState;

#[utoipa::path(
    get,
    path = "/portal/public/employee-messages",
    tag = "Portal Public Employee Messages",
    security(()),
    responses(
        (status = 200, body = ApiResponse<Vec<EmployeeMessageDto>>)
    )
)]
pub(crate) async fn handle_list_public_employee_messages(
    State(state): State<PortalState>,
) -> Result<ApiResponse<Vec<EmployeeMessageDto>>, AppError> {
    Ok(ApiResponse::ok(
        use_cases::list_public_messages(&state).await?,
    ))
}
