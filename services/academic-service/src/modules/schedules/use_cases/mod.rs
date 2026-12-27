pub(crate) mod batch;
pub(crate) mod internal;
pub(crate) mod save_time_slots;
pub(crate) mod schedule_reads;
pub(crate) mod time_slots;

use service_kit::error::AppError;

use crate::modules::schedules::domain::schedule_dto::{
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
        state.employee_lookup.as_ref(),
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
