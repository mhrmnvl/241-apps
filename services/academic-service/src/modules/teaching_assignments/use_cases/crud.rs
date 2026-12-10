use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::teaching_assignments::domain::{
    CreateTeachingAssignmentInput, CreateTeachingAssignmentsResultDto, PagedTeachingAssignments,
    TeachingAssignmentDto, TeachingAssignmentEmployeeDto, TeachingAssignmentListFilter,
    UpdateTeachingAssignmentInput, ValidatedCreateTeachingAssignment,
    ValidatedUpdateTeachingAssignment,
};
use crate::modules::teaching_assignments::repo::{TeachingAssignmentRow, commands, queries};
use crate::shared::active_period::resolve_active_semester_id;
use crate::shared::person_refs::resolve_employee_refs;
use crate::state::AcademicState;

const NOT_FOUND_ERR: &str = "Penugasan mengajar tidak ditemukan";
const SAME_YEAR_ERR: &str = "Kelas dan semester harus berada pada tahun ajaran yang sama";

async fn enrich_many(
    state: &AcademicState,
    rows: Vec<TeachingAssignmentRow>,
) -> Result<Vec<TeachingAssignmentDto>, AppError> {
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
        .map(|row| {
            let employee = employees
                .get(&row.employee_id)
                .cloned()
                .map(TeachingAssignmentEmployeeDto::from);
            row.into_dto(employee)
        })
        .collect())
}

async fn enrich_one(
    state: &AcademicState,
    row: TeachingAssignmentRow,
) -> Result<TeachingAssignmentDto, AppError> {
    enrich_many(state, vec![row])
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| AppError::not_found(NOT_FOUND_ERR))
}

async fn validate_create_refs(
    pool: &PgPool,
    input: &ValidatedCreateTeachingAssignment,
) -> Result<(), AppError> {
    let semester_year = queries::find_live_semester_academic_year(pool, input.semester_id)
        .await?
        .ok_or_else(|| AppError::bad_request("Semester tidak ditemukan"))?;
    if !queries::live_subject_exists(pool, input.subject_id).await? {
        return Err(AppError::bad_request("Mata pelajaran tidak ditemukan"));
    }
    let classrooms =
        queries::find_live_classrooms_academic_years(pool, &input.classroom_ids).await?;
    for &classroom_id in &input.classroom_ids {
        let Some(&classroom_year) = classrooms.get(&classroom_id) else {
            return Err(AppError::bad_request("Kelas tidak ditemukan"));
        };
        if classroom_year != semester_year {
            return Err(AppError::bad_request(SAME_YEAR_ERR));
        }
    }
    Ok(())
}

async fn validate_update_refs(
    pool: &PgPool,
    current: &TeachingAssignmentRow,
    input: &ValidatedUpdateTeachingAssignment,
) -> Result<(), AppError> {
    if let Some(subject_id) = input.subject_id
        && !queries::live_subject_exists(pool, subject_id).await?
    {
        return Err(AppError::bad_request("Mata pelajaran tidak ditemukan"));
    }
    if input.classroom_id.is_some() || input.semester_id.is_some() {
        let classroom_id = input.classroom_id.unwrap_or(current.classroom_id);
        let semester_id = input.semester_id.unwrap_or(current.semester_id);
        let classroom_year = queries::find_live_classroom_academic_year(pool, classroom_id)
            .await?
            .ok_or_else(|| AppError::bad_request("Kelas tidak ditemukan"))?;
        let semester_year = queries::find_live_semester_academic_year(pool, semester_id)
            .await?
            .ok_or_else(|| AppError::bad_request("Semester tidak ditemukan"))?;
        if classroom_year != semester_year {
            return Err(AppError::bad_request(SAME_YEAR_ERR));
        }
    }
    Ok(())
}

pub(crate) async fn list_paged(
    state: &AcademicState,
    filter: &TeachingAssignmentListFilter,
    page: NormalizedPagination,
) -> Result<PagedTeachingAssignments, AppError> {
    let resolved_semester = match filter.semester_id {
        Some(id) => Some(id),
        None => resolve_active_semester_id(&state.pool).await?,
    };
    let (rows, total) = queries::list_paged(&state.pool, filter, resolved_semester, page).await?;
    let items = enrich_many(state, rows).await?;
    Ok(PagedTeachingAssignments { items, total })
}

pub(crate) async fn list_mine(
    state: &AcademicState,
    user_id: Uuid,
    filter: TeachingAssignmentListFilter,
    page: NormalizedPagination,
) -> Result<PagedTeachingAssignments, AppError> {
    let Some(employee_id) = state.hr_lookup.find_employee_id_by_user_id(user_id).await? else {
        return Ok(PagedTeachingAssignments {
            items: Vec::new(),
            total: 0,
        });
    };
    let own_filter = TeachingAssignmentListFilter {
        employee_id: Some(employee_id),
        ..filter
    };
    list_paged(state, &own_filter, page).await
}

pub(crate) async fn get_by_id(
    state: &AcademicState,
    id: Uuid,
) -> Result<TeachingAssignmentDto, AppError> {
    let row = queries::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found(NOT_FOUND_ERR))?;
    enrich_one(state, row).await
}

pub(crate) async fn create(
    state: &AcademicState,
    input: CreateTeachingAssignmentInput,
) -> Result<CreateTeachingAssignmentsResultDto, AppError> {
    let validated = input.validate()?;
    validate_create_refs(&state.pool, &validated).await?;
    let outcome = commands::create_batch_tx(&state.pool, &validated).await?;
    let rows = queries::find_by_ids_ordered(&state.pool, &outcome.created_ids).await?;
    let created = enrich_many(state, rows).await?;
    Ok(CreateTeachingAssignmentsResultDto {
        created,
        skipped: outcome.skipped,
    })
}

pub(crate) async fn update(
    state: &AcademicState,
    id: Uuid,
    input: UpdateTeachingAssignmentInput,
) -> Result<TeachingAssignmentDto, AppError> {
    let validated = input.validate()?;
    let current = queries::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found(NOT_FOUND_ERR))?;
    validate_update_refs(&state.pool, &current, &validated).await?;
    let emp = validated.employee_id.unwrap_or(current.employee_id);
    let cls = validated.classroom_id.unwrap_or(current.classroom_id);
    let subj = validated.subject_id.unwrap_or(current.subject_id);
    let sem = validated.semester_id.unwrap_or(current.semester_id);
    let changed = (emp, cls, subj, sem)
        != (
            current.employee_id,
            current.classroom_id,
            current.subject_id,
            current.semester_id,
        );
    if changed && queries::has_duplicate(&state.pool, emp, cls, subj, sem, Some(id)).await? {
        return Err(AppError::conflict(
            "DUPLICATE_RECORD",
            "Penugasan mengajar sudah ada",
        ));
    }
    let row = commands::update(&state.pool, id, &validated).await?;
    enrich_one(state, row).await
}

pub(crate) async fn delete(state: &AcademicState, id: Uuid) -> Result<(), AppError> {
    commands::soft_delete(&state.pool, id).await
}
