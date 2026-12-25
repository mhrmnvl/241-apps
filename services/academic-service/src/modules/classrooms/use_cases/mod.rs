pub(crate) mod context;
mod context_map;
pub(crate) mod copy;
pub(crate) mod crud;
pub(crate) mod internal;
pub(crate) mod structures_uc;
pub(crate) mod supervisors_uc;

use std::collections::HashMap;

use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::classrooms::domain::{ClassroomDto, ClassroomSupervisorInlineDto};
use crate::modules::classrooms::repo::queries;
use crate::shared::active_period::resolve_active_semester_id;
use crate::shared::person_refs::resolve_employee_refs;
use crate::state::AcademicState;

pub(crate) async fn attach_active_supervisors(
    state: &AcademicState,
    classrooms: &mut [ClassroomDto],
) -> Result<(), AppError> {
    if classrooms.is_empty() {
        return Ok(());
    }
    let Some(semester_id) = resolve_active_semester_id(&state.pool).await? else {
        return Ok(());
    };
    let classroom_ids: Vec<Uuid> = classrooms.iter().map(|c| c.id).collect();
    let rows =
        queries::list_supervisors_for_classrooms(&state.pool, &classroom_ids, semester_id).await?;
    if rows.is_empty() {
        return Ok(());
    }
    let employee_ids: Vec<Uuid> = rows.iter().map(|row| row.employee_id).collect();
    let employees = resolve_employee_refs(
        &employee_ids,
        state.employee_lookup.as_ref(),
        state.profile_lookup.as_ref(),
    )
    .await?;
    let mut by_classroom: HashMap<Uuid, Vec<ClassroomSupervisorInlineDto>> =
        HashMap::with_capacity(rows.len());
    for row in rows {
        let dto = ClassroomSupervisorInlineDto {
            id: row.id,
            classroom_id: row.classroom_id,
            employee_id: row.employee_id,
            semester_id: row.semester_id,
            employee: employees.get(&row.employee_id).cloned(),
        };
        by_classroom.entry(row.classroom_id).or_default().push(dto);
    }
    for classroom in classrooms {
        if let Some(supervisors) = by_classroom.remove(&classroom.id) {
            classroom.classroom_supervisors = supervisors;
        }
    }
    Ok(())
}
