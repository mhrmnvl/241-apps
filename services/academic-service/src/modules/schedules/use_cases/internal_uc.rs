use std::collections::HashMap;

use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::schedules::domain::schedule_dtos::{ScheduleRefDto, TimetableLessonDto};
use crate::modules::schedules::domain::schedule_inputs::LessonsScope;
use crate::modules::schedules::domain::validate_ids_batch;
use crate::modules::schedules::repo::internal_queries;
use crate::shared::active_period::resolve_active_semester_id;
use crate::shared::day::Day;
use crate::state::AcademicState;

pub(crate) async fn list_refs_by_ids(
    pool: &PgPool,
    ids: &[Uuid],
) -> Result<Vec<ScheduleRefDto>, AppError> {
    let unique = validate_ids_batch(ids)?;
    if unique.is_empty() {
        return Ok(Vec::new());
    }
    internal_queries::find_refs_by_ids(pool, &unique).await
}

pub(crate) async fn list_lessons(
    state: &AcademicState,
    day: Day,
    classroom_id: Option<Uuid>,
    employee_id: Option<Uuid>,
) -> Result<Vec<TimetableLessonDto>, AppError> {
    let scope = LessonsScope::from_xor(classroom_id, employee_id)?;
    let Some(active_sem) = resolve_active_semester_id(&state.pool).await? else {
        return Ok(Vec::new());
    };
    let rows = internal_queries::find_lessons(&state.pool, day, active_sem, scope).await?;
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let employee_ids: Vec<Uuid> = rows.iter().map(|row| row.employee_id).collect();
    let employees = state
        .employee_lookup
        .list_employees_by_ids(&employee_ids)
        .await?;
    let user_ids: HashMap<Uuid, Uuid> = employees
        .into_iter()
        .map(|emp| (emp.id, emp.user_id))
        .collect();
    Ok(rows
        .into_iter()
        .map(|row| {
            let user_id = user_ids.get(&row.employee_id).copied();
            row.into_dto(user_id)
        })
        .collect())
}
