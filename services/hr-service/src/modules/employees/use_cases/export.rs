use platform_core::error::AppError;
use uuid::Uuid;

use super::super::domain::{
    EmployeeDto, ExportEmployeesFilter, attach_user, filter_and_sort_employees, to_export_row,
    user_from_profile,
};
use super::super::repo;
use crate::shared::excel::writer::{EmployeeExportRow, build_employees_export};
use crate::state::HrState;

pub(crate) async fn execute(
    state: &HrState,
    filter: &ExportEmployeesFilter,
) -> Result<Vec<u8>, AppError> {
    let records =
        repo::queries::find_all_for_list(&state.pool, filter.employment_type_id, None, None)
            .await?;
    if records.is_empty() {
        return build_employees_export(&[]);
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
    let rows: Vec<EmployeeExportRow> = sorted.iter().map(to_export_row).collect();
    build_employees_export(&rows)
}
