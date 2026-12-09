pub(crate) mod batch_uc;
pub(crate) mod internal_uc;
pub(crate) mod schedule_reads_uc;
pub(crate) mod schedules_uc;
pub(crate) mod time_slots_uc;

use platform_core::error::AppError;

use crate::modules::schedules::domain::schedule_dtos::{
    ScheduleConflictInfo, teacher_conflict_error,
};
use crate::shared::person_refs::resolve_employee_refs;
use crate::state::AcademicState;

pub(super) async fn resolve_teacher_conflict_error(
    state: &AcademicState,
    conflict: &ScheduleConflictInfo,
) -> AppError {
    match resolve_employee_refs(
        &[conflict.employee_id],
        state.hr_lookup.as_ref(),
        state.profile_lookup.as_ref(),
    )
    .await
    {
        Ok(employees) => {
            let name = employees
                .get(&conflict.employee_id)
                .and_then(|emp| emp.user.as_ref())
                .map(|user| user.profile.name.as_str());
            teacher_conflict_error(conflict, name)
        }
        Err(err) => err,
    }
}
