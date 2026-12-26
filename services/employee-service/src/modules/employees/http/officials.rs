use axum::extract::{Query, State};
use serde::Deserialize;
use service_kit::caller::Caller;
use service_kit::error::AppError;
use service_kit::response::ApiResponse;
use utoipa::IntoParams;

use super::super::domain::OfficialDto;
use super::super::use_cases::officials;
use crate::state::EmployeeState;

#[derive(Debug, Deserialize, IntoParams)]
pub(crate) struct OfficialsQuery {
    #[param(example = "PRINCIPAL,VICE_PRINCIPAL_CURRICULUM")]
    pub codes: String,
}

#[utoipa::path(
    get,
    path = "/employees/officials",
    tag = "Employees",
    params(OfficialsQuery),
    security(("bearerAuth" = []), ("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<Vec<OfficialDto>>),
        (status = 503)
    )
)]
pub(crate) async fn handle_officials(
    _caller: Caller,
    State(state): State<EmployeeState>,
    Query(query): Query<OfficialsQuery>,
) -> Result<ApiResponse<Vec<OfficialDto>>, AppError> {
    Ok(ApiResponse::ok(
        officials::execute(&state, &query.codes).await?,
    ))
}
