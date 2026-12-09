use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use sqlx::PgPool;
use uuid::Uuid;

use super::dependents;
use crate::modules::semesters::domain::{
    CreateSemesterInput, PagedSemesters, SemesterContextDto, SemesterCountDto, SemesterDto,
    SemesterListFilter, SemesterSummaryDto, UpdateSemesterInput, ValidatedUpdateSemester,
    merge_patch_date, validate_date_range, validate_ids_batch,
};
use crate::modules::semesters::repo::{commands, queries};
use crate::state::AcademicState;

pub(crate) async fn list_paged(
    state: &AcademicState,
    filter: &SemesterListFilter<'_>,
    page: NormalizedPagination,
) -> Result<PagedSemesters, AppError> {
    let (mut items, total) = queries::list_paged(&state.pool, filter, page).await?;
    if !items.is_empty() {
        let ids: Vec<Uuid> = items.iter().map(|item| item.id).collect();
        let (enrollments, assignments) = tokio::try_join!(
            state.student_lookup.count_enrollments_by_semesters(&ids),
            queries::count_teaching_assignments_by_semesters(&state.pool, &ids),
        )?;
        for item in &mut items {
            item.count = Some(SemesterCountDto {
                enrollments: enrollments.get(&item.id).copied().unwrap_or(0),
                teaching_assignments: assignments.get(&item.id).copied().unwrap_or(0),
            });
        }
    }
    Ok(PagedSemesters { items, total })
}

pub(crate) async fn get_by_id(pool: &PgPool, id: Uuid) -> Result<SemesterDto, AppError> {
    queries::find_by_id(pool, id).await
}

pub(crate) async fn create(
    pool: &PgPool,
    input: CreateSemesterInput,
) -> Result<SemesterDto, AppError> {
    let validated = input.validate()?;
    let year_active = queries::find_academic_year_is_active(pool, validated.academic_year_id)
        .await?
        .ok_or_else(|| AppError::not_found("Tahun ajaran tidak ditemukan"))?;
    if !queries::semester_type_exists(pool, validated.type_id).await? {
        return Err(AppError::not_found("Tipe semester tidak ditemukan"));
    }
    if queries::has_duplicate_year_type(pool, validated.academic_year_id, validated.type_id, None)
        .await?
    {
        return Err(AppError::conflict(
            "DUPLICATE_RECORD",
            "Semester untuk tahun ajaran dan tipe tersebut sudah terdaftar",
        ));
    }
    if validated.is_active {
        if !year_active {
            return Err(AppError::bad_request(
                "Tidak dapat mengaktifkan semester pada tahun ajaran yang tidak aktif",
            ));
        }
        return commands::insert_active_tx(pool, &validated).await;
    }
    commands::insert_inactive(pool, &validated).await
}

async fn validate_update_references(
    state: &AcademicState,
    current: &SemesterDto,
    validated: &ValidatedUpdateSemester,
    moving_year: bool,
    moving_type: bool,
) -> Result<(), AppError> {
    if (moving_year || moving_type)
        && let Some(dep) = dependents::find_first_dependent(state, current.id).await?
    {
        return Err(AppError::conflict(
            "SEMESTER_HAS_DEPENDENTS",
            format!(
                "Semester sudah memiliki {dep}, sehingga tahun ajaran atau tipe semester tidak dapat diubah"
            ),
        ));
    }
    if moving_year && let Some(year_id) = validated.academic_year_id {
        let year_active = queries::find_academic_year_is_active(&state.pool, year_id)
            .await?
            .ok_or_else(|| AppError::not_found("Tahun ajaran tidak ditemukan"))?;
        if current.is_active && !year_active {
            return Err(AppError::bad_request(
                "Semester aktif tidak dapat dipindahkan ke tahun ajaran yang tidak aktif",
            ));
        }
    }
    if let Some(type_id) = validated.type_id
        && !queries::semester_type_exists(&state.pool, type_id).await?
    {
        return Err(AppError::not_found("Tipe semester tidak ditemukan"));
    }
    if moving_year || moving_type {
        let target_year = validated
            .academic_year_id
            .unwrap_or(current.academic_year_id);
        let target_type = validated.type_id.unwrap_or(current.type_id);
        if queries::has_duplicate_year_type(&state.pool, target_year, target_type, Some(current.id))
            .await?
        {
            return Err(AppError::conflict(
                "DUPLICATE_RECORD",
                "Semester untuk tahun ajaran dan tipe tersebut sudah terdaftar",
            ));
        }
    }
    Ok(())
}

pub(crate) async fn update(
    state: &AcademicState,
    id: Uuid,
    input: UpdateSemesterInput,
) -> Result<SemesterDto, AppError> {
    let validated = input.validate()?;
    let current = queries::find_by_id(&state.pool, id).await?;
    let moving_year = validated
        .academic_year_id
        .is_some_and(|year_id| year_id != current.academic_year_id);
    let moving_type = validated
        .type_id
        .is_some_and(|type_id| type_id != current.type_id);

    validate_update_references(state, &current, &validated, moving_year, moving_type).await?;

    let merged_start = merge_patch_date(current.start_date, &validated.start_date);
    let merged_end = merge_patch_date(current.end_date, &validated.end_date);
    validate_date_range(merged_start, merged_end)?;

    commands::update_tx(&state.pool, id, &validated, moving_year).await
}

pub(crate) async fn get_active_context(
    pool: &PgPool,
) -> Result<Option<SemesterContextDto>, AppError> {
    queries::find_active_context(pool).await
}

pub(crate) async fn list_all_contexts(pool: &PgPool) -> Result<Vec<SemesterContextDto>, AppError> {
    queries::list_all_contexts(pool).await
}

pub(crate) async fn list_contexts_by_ids(
    pool: &PgPool,
    ids: &[Uuid],
) -> Result<Vec<SemesterContextDto>, AppError> {
    let unique = validate_ids_batch(ids)?;
    if unique.is_empty() {
        return Ok(Vec::new());
    }
    queries::list_contexts_by_ids(pool, &unique).await
}

pub(crate) async fn list_contexts_by_academic_year(
    pool: &PgPool,
    academic_year_id: Uuid,
) -> Result<Vec<SemesterContextDto>, AppError> {
    queries::list_contexts_by_academic_year(pool, academic_year_id).await
}

pub(crate) async fn get_context_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<SemesterContextDto>, AppError> {
    queries::find_context_by_id(pool, id).await
}

pub(crate) async fn get_summary_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<SemesterSummaryDto>, AppError> {
    queries::find_summary_by_id(pool, id).await
}
