use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::academic_years::domain::AcademicYearDto;
use crate::modules::academic_years::repo::{lifecycle, queries};
use crate::state::AcademicState;

async fn ensure_no_year_usage(state: &AcademicState, year_id: Uuid) -> Result<(), AppError> {
    if queries::has_active_teaching_assignments(&state.pool, year_id).await? {
        return Err(AppError::bad_request(
            "Tahun ajaran masih memiliki penugasan mengajar aktif",
        ));
    }
    let semester_ids = queries::list_semester_ids(&state.pool, year_id).await?;
    if !semester_ids.is_empty() {
        let counts = state
            .student_lookup
            .count_enrollments_by_semesters(&semester_ids)
            .await?;
        if counts.values().any(|&count| count > 0) {
            return Err(AppError::bad_request(
                "Tahun ajaran masih memiliki data pendaftaran siswa",
            ));
        }
    }
    Ok(())
}

pub(crate) async fn activate(state: &AcademicState, id: Uuid) -> Result<AcademicYearDto, AppError> {
    lifecycle::activate_tx(&state.pool, id).await
}

pub(crate) async fn deactivate(
    state: &AcademicState,
    id: Uuid,
) -> Result<AcademicYearDto, AppError> {
    let year = queries::find_by_id(&state.pool, id).await?;
    if !year.is_active {
        return Ok(year);
    }
    ensure_no_year_usage(state, id).await?;
    if !queries::has_other_active_year(&state.pool, id).await? {
        return Err(AppError::bad_request(
            "Tidak dapat menonaktifkan satu-satunya tahun ajaran yang aktif",
        ));
    }
    lifecycle::deactivate_tx(&state.pool, id).await
}

pub(crate) async fn delete(state: &AcademicState, id: Uuid) -> Result<(), AppError> {
    let year = queries::find_by_id(&state.pool, id).await?;
    if year.is_active {
        return Err(AppError::bad_request(
            "Tidak dapat menghapus tahun ajaran yang sedang aktif",
        ));
    }
    ensure_no_year_usage(state, id).await?;
    lifecycle::soft_delete_tx(&state.pool, id).await
}
