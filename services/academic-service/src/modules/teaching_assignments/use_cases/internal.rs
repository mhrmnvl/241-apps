use std::collections::HashMap;

use service_kit::error::AppError;
use service_kit::ids::{dedup_uuids, unique_batch};
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::teaching_assignments::domain::{
    AssignmentRemovalDto, RemoveEmptyAssignmentRequest, TeachingAssignmentDetailDto,
    TeachingAssignmentExistsDto, TeachingAssignmentRefDto, TeachingLoadDto,
    UnscheduledAssignmentDto,
};
use crate::modules::teaching_assignments::repo::{
    TeachingAssignmentDetailRow, empty_assignments, internal_queries,
};
use crate::shared::person_refs::resolve_employee_refs;
use crate::state::AcademicState;

async fn enrich_details(
    state: &AcademicState,
    rows: Vec<TeachingAssignmentDetailRow>,
) -> Result<Vec<TeachingAssignmentDetailDto>, AppError> {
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
            let employee_user_id = user_ids.get(&row.employee_id).copied();
            row.into_dto(employee_user_id)
        })
        .collect())
}

pub(crate) async fn list_by_ids(
    state: &AcademicState,
    ids: &[Uuid],
) -> Result<Vec<TeachingAssignmentDetailDto>, AppError> {
    let unique = unique_batch(ids)?;
    if unique.is_empty() {
        return Ok(Vec::new());
    }
    let rows = internal_queries::find_details_by_ids(&state.pool, &unique).await?;
    enrich_details(state, rows).await
}

pub(crate) async fn list_by_employee(
    state: &AcademicState,
    employee_id: Uuid,
    semester_id: Uuid,
) -> Result<Vec<TeachingAssignmentDetailDto>, AppError> {
    let rows =
        internal_queries::find_details_by_employee(&state.pool, employee_id, semester_id).await?;
    enrich_details(state, rows).await
}

pub(crate) async fn list_by_classroom(
    state: &AcademicState,
    classroom_id: Uuid,
    semester_id: Uuid,
) -> Result<Vec<TeachingAssignmentDetailDto>, AppError> {
    let rows =
        internal_queries::find_details_by_classroom(&state.pool, classroom_id, semester_id).await?;
    enrich_details(state, rows).await
}

pub(crate) async fn find_ref(
    pool: &PgPool,
    classroom_id: Uuid,
    subject_id: Uuid,
    semester_id: Uuid,
) -> Result<Option<TeachingAssignmentRefDto>, AppError> {
    let id =
        internal_queries::find_id_by_tuple(pool, classroom_id, subject_id, semester_id).await?;
    Ok(id.map(|id| TeachingAssignmentRefDto { id }))
}

pub(crate) async fn list_employee_ids(
    pool: &PgPool,
    academic_year_id: Uuid,
) -> Result<Vec<Uuid>, AppError> {
    internal_queries::list_employee_ids_for_academic_year(pool, academic_year_id).await
}

pub(crate) async fn summarize_load(
    pool: &PgPool,
    employee_id: Uuid,
    semester_id: Uuid,
) -> Result<TeachingLoadDto, AppError> {
    internal_queries::summarize_load(pool, employee_id, semester_id).await
}

pub(crate) async fn exists(
    pool: &PgPool,
    id: Uuid,
    employee_id: Option<Uuid>,
) -> Result<TeachingAssignmentExistsDto, AppError> {
    let found = internal_queries::exists(pool, id, employee_id).await?;
    Ok(TeachingAssignmentExistsDto { exists: found })
}

pub(crate) async fn list_unscheduled(
    state: &AcademicState,
    semester_id: Uuid,
) -> Result<Vec<UnscheduledAssignmentDto>, AppError> {
    let rows = empty_assignments::find_unscheduled(&state.pool, semester_id).await?;
    let ids = dedup_uuids(rows.iter().map(|row| row.employee_id));
    let employees = resolve_employee_refs(
        &ids,
        state.employee_lookup.as_ref(),
        state.profile_lookup.as_ref(),
    )
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| {
            let teacher_name = employees
                .get(&row.employee_id)
                .and_then(|employee| employee.user.as_ref())
                .map_or_else(|| "-".to_owned(), |user| user.profile.name.clone());
            row.into_dto(teacher_name)
        })
        .collect())
}

pub(crate) async fn remove_empty(
    pool: &PgPool,
    id: Uuid,
    input: &RemoveEmptyAssignmentRequest,
) -> Result<AssignmentRemovalDto, AppError> {
    let removed = empty_assignments::remove_empty(pool, id, input).await?;
    Ok(AssignmentRemovalDto { removed })
}
