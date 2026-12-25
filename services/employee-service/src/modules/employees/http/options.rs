use axum::extract::{Query, State};
use platform_core::caller::Caller;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::pagination::PaginationParams;
use platform_core::response::PaginatedResponse;
use serde::Deserialize;
use utoipa::IntoParams;

use super::super::domain::{EmployeeOptionDto, ListEmployeesFilter};
use super::super::use_cases::list;
use crate::state::EmployeeState;

#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EmployeeOptionsQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub search: Option<String>,
    pub is_active: Option<bool>,
}

#[utoipa::path(
    get,
    path = "/employees/options",
    tag = "Employees",
    params(EmployeeOptionsQuery),
    security(("bearerAuth" = []), ("provisioningToken" = [])),
    responses(
        (status = 200, body = PaginatedResponse<EmployeeOptionDto>),
        (status = 401, body = ErrorEnvelope),
        (status = 403, body = ErrorEnvelope),
        (status = 503, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_employee_options(
    caller: Caller,
    State(state): State<EmployeeState>,
    Query(query): Query<EmployeeOptionsQuery>,
) -> Result<PaginatedResponse<EmployeeOptionDto>, AppError> {
    caller.assert_permissions(&["employees.read"])?;
    let page = PaginationParams {
        page: query.page,
        limit: query.limit,
    }
    .validated()?;
    let filter = ListEmployeesFilter {
        search: query.search,
        employment_type_id: None,
        academic_year_id: None,
        position_category_id: None,
        is_active: query.is_active,
    };
    let result = list::execute(&state, &filter, page).await?;
    Ok(PaginatedResponse::new(
        result.items.into_iter().map(Into::into).collect(),
        result.total,
        page.page,
        page.limit,
    ))
}
