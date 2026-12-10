use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::grades::domain::{AssignCurriculumInput, GradeAcademicYearDto};
use crate::modules::grades::repo::grade_years_repo;

pub(crate) async fn list_all(
    pool: &PgPool,
    academic_year_id: Option<Uuid>,
) -> Result<Vec<GradeAcademicYearDto>, AppError> {
    grade_years_repo::list_all(pool, academic_year_id).await
}

pub(crate) async fn assign(
    pool: &PgPool,
    input: &AssignCurriculumInput,
) -> Result<GradeAcademicYearDto, AppError> {
    if !grade_years_repo::grade_exists(pool, input.grade_id).await? {
        return Err(AppError::not_found("Tingkat tidak ditemukan"));
    }
    if !grade_years_repo::academic_year_exists(pool, input.academic_year_id).await? {
        return Err(AppError::not_found("Tahun ajaran tidak ditemukan"));
    }
    let curriculum_year_id =
        grade_years_repo::find_curriculum_academic_year_id(pool, input.curriculum_id)
            .await?
            .ok_or_else(|| AppError::not_found("Kurikulum tidak ditemukan"))?;
    if curriculum_year_id != input.academic_year_id {
        return Err(AppError::bad_request(
            "Kurikulum harus berasal dari tahun ajaran yang sama",
        ));
    }
    grade_years_repo::upsert(pool, input).await
}

pub(crate) async fn remove(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    grade_years_repo::hard_delete(pool, id).await
}
