use std::collections::HashMap;

use platform_core::error::AppError;
use platform_core::ids::unique_batch;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::teaching_assignments::domain::{
    TeachingAssignmentDetailDto, TeachingAssignmentExistsDto, TeachingAssignmentRefDto,
    TeachingLoadDto,
};
use crate::modules::teaching_assignments::repo::{TeachingAssignmentDetailRow, internal_queries};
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
