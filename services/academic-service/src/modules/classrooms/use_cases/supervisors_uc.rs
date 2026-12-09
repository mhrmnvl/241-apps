use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use uuid::Uuid;

use super::context_map::map_supervisor;
use crate::modules::classrooms::domain::context::ClassroomContextSupervisorDto;
use crate::modules::classrooms::domain::roles::{
    ClassroomSupervisorListFilter, CreateClassroomSupervisorInput, PagedClassroomSupervisors,
    UpdateClassroomSupervisorInput,
};
use crate::modules::classrooms::repo::context_queries::ContextSupervisorRow;
use crate::modules::classrooms::repo::{queries, supervisors_repo};
use crate::shared::active_period::resolve_active_semester_id;
use crate::shared::person_refs::resolve_employee_refs;
use crate::state::AcademicState;

async fn enrich_many(
    state: &AcademicState,
    rows: Vec<ContextSupervisorRow>,
) -> Result<Vec<ClassroomContextSupervisorDto>, AppError> {
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let employee_ids: Vec<Uuid> = rows.iter().map(|row| row.employee_id).collect();
    let employees = resolve_employee_refs(
        &employee_ids,
        state.hr_lookup.as_ref(),
        state.profile_lookup.as_ref(),
    )
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| map_supervisor(row, &employees))
        .collect())
}

async fn enrich_one(
    state: &AcademicState,
    row: ContextSupervisorRow,
) -> Result<ClassroomContextSupervisorDto, AppError> {
    let employees = resolve_employee_refs(
        &[row.employee_id],
        state.hr_lookup.as_ref(),
        state.profile_lookup.as_ref(),
    )
    .await?;
    Ok(map_supervisor(row, &employees))
}

async fn ensure_employee_exists(state: &AcademicState, employee_id: Uuid) -> Result<(), AppError> {
    if !state.hr_lookup.employee_exists(employee_id).await? {
        return Err(AppError::not_found("Pegawai tidak ditemukan"));
    }
    Ok(())
}

pub(crate) async fn list_paged(
    state: &AcademicState,
    filter: &ClassroomSupervisorListFilter,
    page: NormalizedPagination,
) -> Result<PagedClassroomSupervisors, AppError> {
    let resolved_semester = match filter.semester_id {
        Some(id) => Some(id),
        None => resolve_active_semester_id(&state.pool).await?,
    };
    let (rows, total) =
        supervisors_repo::list_paged(&state.pool, filter, resolved_semester, page).await?;
    let items = enrich_many(state, rows).await?;
    Ok(PagedClassroomSupervisors { items, total })
}

pub(crate) async fn get_by_id(
    state: &AcademicState,
    id: Uuid,
) -> Result<ClassroomContextSupervisorDto, AppError> {
    let row = supervisors_repo::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("Wali kelas tidak ditemukan"))?;
    enrich_one(state, row).await
}

pub(crate) async fn create(
    state: &AcademicState,
    input: CreateClassroomSupervisorInput,
) -> Result<ClassroomContextSupervisorDto, AppError> {
    if !queries::live_classroom_exists(&state.pool, input.classroom_id).await? {
        return Err(AppError::not_found("Kelas tidak ditemukan"));
    }
    if !queries::live_semester_exists(&state.pool, input.semester_id).await? {
        return Err(AppError::not_found("Semester tidak ditemukan"));
    }
    ensure_employee_exists(state, input.employee_id).await?;
    if supervisors_repo::has_duplicate(&state.pool, input.classroom_id, input.semester_id, None)
        .await?
    {
        return Err(AppError::conflict(
            "DUPLICATE_RECORD",
            "Kelas sudah memiliki wali kelas pada semester ini",
        ));
    }
    let row = supervisors_repo::insert(&state.pool, &input).await?;
    enrich_one(state, row).await
}

pub(crate) async fn update(
    state: &AcademicState,
    id: Uuid,
    input: UpdateClassroomSupervisorInput,
) -> Result<ClassroomContextSupervisorDto, AppError> {
    let current = supervisors_repo::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("Wali kelas tidak ditemukan"))?;
    if let Some(classroom_id) = input.classroom_id
        && classroom_id != current.classroom_id
        && !queries::live_classroom_exists(&state.pool, classroom_id).await?
    {
        return Err(AppError::not_found("Kelas tidak ditemukan"));
    }
    if let Some(semester_id) = input.semester_id
        && semester_id != current.semester_id
        && !queries::live_semester_exists(&state.pool, semester_id).await?
    {
        return Err(AppError::not_found("Semester tidak ditemukan"));
    }
    if let Some(employee_id) = input.employee_id {
        ensure_employee_exists(state, employee_id).await?;
    }
    let effective_classroom = input.classroom_id.unwrap_or(current.classroom_id);
    let effective_semester = input.semester_id.unwrap_or(current.semester_id);
    if (effective_classroom != current.classroom_id || effective_semester != current.semester_id)
        && supervisors_repo::has_duplicate(
            &state.pool,
            effective_classroom,
            effective_semester,
            Some(id),
        )
        .await?
    {
        return Err(AppError::conflict(
            "DUPLICATE_RECORD",
            "Kelas sudah memiliki wali kelas pada semester ini",
        ));
    }
    let row = supervisors_repo::update(&state.pool, id, &input).await?;
    enrich_one(state, row).await
}

pub(crate) async fn delete(state: &AcademicState, id: Uuid) -> Result<(), AppError> {
    supervisors_repo::soft_delete(&state.pool, id).await
}
