use std::collections::HashMap;

use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use uuid::Uuid;

use super::context_map::map_structure;
use crate::modules::classrooms::domain::context::ClassroomContextStructureDto;
use crate::modules::classrooms::domain::roles::{
    ClassroomStructureListFilter, CreateClassroomStructureInput, OfficerIds,
    PagedClassroomStructures, UpdateClassroomStructureInput,
};
use crate::modules::classrooms::repo::context_queries::ContextStructureRow;
use crate::modules::classrooms::repo::{queries, structures_repo};
use crate::shared::active_period::resolve_active_semester_id;
use crate::shared::person_refs::{StudentPersonRef, resolve_student_refs};
use crate::state::AcademicState;

fn collect_student_ids(rows: &[ContextStructureRow]) -> Vec<Uuid> {
    let mut ids = Vec::with_capacity(rows.len() * 4);
    for row in rows {
        ids.extend(
            [
                row.president_id,
                row.vice_president_id,
                row.secretary_id,
                row.treasurer_id,
            ]
            .into_iter()
            .flatten(),
        );
    }
    ids
}

async fn resolve_students_for_rows(
    state: &AcademicState,
    rows: &[ContextStructureRow],
) -> Result<HashMap<Uuid, StudentPersonRef>, AppError> {
    let student_ids = collect_student_ids(rows);
    if student_ids.is_empty() {
        return Ok(HashMap::new());
    }
    resolve_student_refs(
        &student_ids,
        state.student_lookup.as_ref(),
        state.profile_lookup.as_ref(),
    )
    .await
}

async fn enrich_many(
    state: &AcademicState,
    rows: Vec<ContextStructureRow>,
) -> Result<Vec<ClassroomContextStructureDto>, AppError> {
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let students = resolve_students_for_rows(state, &rows).await?;
    Ok(rows
        .into_iter()
        .map(|row| map_structure(row, &students))
        .collect())
}

async fn enrich_one(
    state: &AcademicState,
    row: ContextStructureRow,
) -> Result<ClassroomContextStructureDto, AppError> {
    let students = resolve_students_for_rows(state, std::slice::from_ref(&row)).await?;
    Ok(map_structure(row, &students))
}

pub(crate) async fn list_paged(
    state: &AcademicState,
    filter: &ClassroomStructureListFilter,
    page: NormalizedPagination,
) -> Result<PagedClassroomStructures, AppError> {
    let resolved_semester = match filter.semester_id {
        Some(id) => Some(id),
        None => resolve_active_semester_id(&state.pool).await?,
    };
    let (rows, total) =
        structures_repo::list_paged(&state.pool, filter, resolved_semester, page).await?;
    let items = enrich_many(state, rows).await?;
    Ok(PagedClassroomStructures { items, total })
}

pub(crate) async fn create(
    state: &AcademicState,
    input: CreateClassroomStructureInput,
) -> Result<ClassroomContextStructureDto, AppError> {
    OfficerIds::from_create(&input).validate_distinct()?;
    if !queries::live_classroom_exists(&state.pool, input.classroom_id).await? {
        return Err(AppError::not_found("Kelas tidak ditemukan"));
    }
    if !queries::live_semester_exists(&state.pool, input.semester_id).await? {
        return Err(AppError::not_found("Semester tidak ditemukan"));
    }
    if structures_repo::has_duplicate(&state.pool, input.classroom_id, input.semester_id, None)
        .await?
    {
        return Err(AppError::conflict(
            "DUPLICATE_RECORD",
            "Struktur kelas sudah terdaftar untuk kelas dan semester ini",
        ));
    }
    let row = structures_repo::insert(&state.pool, &input).await?;
    enrich_one(state, row).await
}

pub(crate) async fn update(
    state: &AcademicState,
    id: Uuid,
    input: UpdateClassroomStructureInput,
) -> Result<ClassroomContextStructureDto, AppError> {
    let current = structures_repo::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("Struktur kelas tidak ditemukan"))?;
    let current_officers = OfficerIds {
        president_id: current.president_id,
        vice_president_id: current.vice_president_id,
        secretary_id: current.secretary_id,
        treasurer_id: current.treasurer_id,
    };
    let merged_officers = current_officers.merge_patch(&input).validate_distinct()?;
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
    let effective_classroom = input.classroom_id.unwrap_or(current.classroom_id);
    let effective_semester = input.semester_id.unwrap_or(current.semester_id);
    if (effective_classroom != current.classroom_id || effective_semester != current.semester_id)
        && structures_repo::has_duplicate(
            &state.pool,
            effective_classroom,
            effective_semester,
            Some(id),
        )
        .await?
    {
        return Err(AppError::conflict(
            "DUPLICATE_RECORD",
            "Struktur kelas sudah terdaftar untuk kelas dan semester ini",
        ));
    }
    let row = structures_repo::update(
        &state.pool,
        id,
        effective_classroom,
        effective_semester,
        merged_officers,
    )
    .await?;
    enrich_one(state, row).await
}

pub(crate) async fn delete(state: &AcademicState, id: Uuid) -> Result<(), AppError> {
    structures_repo::soft_delete(&state.pool, id).await
}
