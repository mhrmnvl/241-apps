use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use sqlx::PgPool;
use uuid::Uuid;

use super::attach_active_supervisors;
use crate::modules::classrooms::domain::{
    ClassroomDto, ClassroomListFilter, CreateClassroomInput, PagedClassrooms, UpdateClassroomInput,
    ValidatedUpdateClassroom,
};
use crate::modules::classrooms::repo::{commands, queries};
use crate::shared::active_period::resolve_active_academic_year_id;
use crate::state::AcademicState;

pub(crate) async fn list_paged(
    state: &AcademicState,
    filter: &ClassroomListFilter<'_>,
    page: NormalizedPagination,
) -> Result<PagedClassrooms, AppError> {
    let resolved_year = match filter.academic_year_id {
        Some(id) => Some(id),
        None => resolve_active_academic_year_id(&state.pool).await?,
    };
    let (mut items, total) = queries::list_paged(&state.pool, filter, resolved_year, page).await?;
    attach_active_supervisors(state, &mut items).await?;
    Ok(PagedClassrooms { items, total })
}

pub(crate) async fn get_by_id(state: &AcademicState, id: Uuid) -> Result<ClassroomDto, AppError> {
    let classroom = queries::find_by_id(&state.pool, id).await?;
    let mut list = [classroom];
    attach_active_supervisors(state, &mut list).await?;
    let [enriched] = list;
    Ok(enriched)
}

pub(crate) async fn create(
    pool: &PgPool,
    input: CreateClassroomInput,
) -> Result<ClassroomDto, AppError> {
    let validated = input.validate()?;
    if !queries::academic_year_exists(pool, validated.academic_year_id).await? {
        return Err(AppError::not_found("Tahun ajaran tidak ditemukan"));
    }
    if !queries::grade_exists(pool, validated.grade_id).await? {
        return Err(AppError::not_found("Tingkat tidak ditemukan"));
    }
    if queries::has_duplicate_year_code(pool, validated.academic_year_id, &validated.code, None)
        .await?
    {
        return Err(AppError::conflict(
            "DUPLICATE_RECORD",
            "Kode kelas sudah digunakan pada tahun ajaran ini",
        ));
    }
    commands::insert(pool, &validated).await
}

async fn validate_update_guards(
    state: &AcademicState,
    current: &ClassroomDto,
    validated: &ValidatedUpdateClassroom,
) -> Result<(), AppError> {
    let moving_year = validated
        .academic_year_id
        .is_some_and(|year_id| year_id != current.academic_year_id);
    let moving_grade = validated
        .grade_id
        .is_some_and(|grade_id| grade_id != current.grade_id);
    if moving_year || moving_grade {
        let (enrollments, assignments) = tokio::try_join!(
            state
                .student_lookup
                .count_enrollments_by_classroom(current.id),
            queries::count_teaching_assignments(&state.pool, current.id),
        )?;
        if enrollments > 0 || assignments > 0 {
            return Err(AppError::conflict(
                "CLASSROOM_HAS_DEPENDENTS",
                "Kelas sudah memiliki pendaftaran siswa atau penugasan mengajar aktif sehingga tahun ajaran dan tingkat tidak dapat diubah",
            ));
        }
    }
    if let Some(year_id) = validated.academic_year_id
        && !queries::academic_year_exists(&state.pool, year_id).await?
    {
        return Err(AppError::not_found("Tahun ajaran tidak ditemukan"));
    }
    if let Some(grade_id) = validated.grade_id
        && !queries::grade_exists(&state.pool, grade_id).await?
    {
        return Err(AppError::not_found("Tingkat tidak ditemukan"));
    }
    let target_year = validated
        .academic_year_id
        .unwrap_or(current.academic_year_id);
    let target_code = validated.code.as_deref().unwrap_or(&current.code);
    if (target_year != current.academic_year_id || target_code != current.code)
        && queries::has_duplicate_year_code(&state.pool, target_year, target_code, Some(current.id))
            .await?
    {
        return Err(AppError::conflict(
            "DUPLICATE_RECORD",
            "Kode kelas sudah digunakan pada tahun ajaran ini",
        ));
    }
    Ok(())
}

pub(crate) async fn update(
    state: &AcademicState,
    id: Uuid,
    input: UpdateClassroomInput,
) -> Result<ClassroomDto, AppError> {
    let validated = input.validate()?;
    let current = queries::find_by_id(&state.pool, id).await?;
    validate_update_guards(state, &current, &validated).await?;
    let updated = commands::update(&state.pool, id, &validated).await?;
    let mut list = [updated];
    attach_active_supervisors(state, &mut list).await?;
    let [enriched] = list;
    Ok(enriched)
}

pub(crate) async fn delete(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    commands::soft_delete(pool, id).await
}
