use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use uuid::Uuid;

use super::super::domain::{
    EmployeeDto, ListEmployeesFilter, attach_user, filter_and_sort_employees, user_from_profile,
};
use super::super::repo;
use crate::state::HrState;

pub(crate) struct EmployeePage {
    pub items: Vec<EmployeeDto>,
    pub total: i64,
}

pub(crate) async fn execute(
    state: &HrState,
    filter: &ListEmployeesFilter,
    page: NormalizedPagination,
) -> Result<EmployeePage, AppError> {
    let academic_ids = match filter.academic_year_id {
        Some(ay_id) => {
            let ids = state
                .academic_lookup
                .list_employee_ids_for_academic_year(ay_id)
                .await?;
            if ids.is_empty() {
                return Ok(EmployeePage {
                    items: Vec::new(),
                    total: 0,
                });
            }
            Some(ids)
        }
        None => None,
    };

    let records = repo::queries::find_all_for_list(
        &state.pool,
        filter.employment_type_id,
        filter.position_category_id,
        academic_ids.as_deref(),
    )
    .await?;
    if records.is_empty() {
        return Ok(EmployeePage {
            items: Vec::new(),
            total: 0,
        });
    }

    let user_ids: Vec<Uuid> = records.iter().map(|r| r.user_id).collect();
    let mut profiles = state.profile_lookup.find_by_user_ids(&user_ids).await?;
    let dtos: Vec<EmployeeDto> = records
        .into_iter()
        .map(|rec| {
            let user = profiles.remove(&rec.user_id).map(user_from_profile);
            attach_user(rec, user)
        })
        .collect();

    let sorted = filter_and_sort_employees(dtos, filter.search.as_deref(), filter.is_active);
    let total = i64::try_from(sorted.len()).unwrap_or(i64::MAX);
    let offset = usize::try_from(page.offset).unwrap_or(usize::MAX);
    let limit = usize::try_from(page.limit).unwrap_or(0);
    let items = sorted.into_iter().skip(offset).take(limit).collect();
    Ok(EmployeePage { items, total })
}
