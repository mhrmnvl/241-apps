use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::classrooms::domain::{
    ClassroomDetailDto, ClassroomSummaryDto, GradeLevelRefDto, SupervisedClassroomDto,
    SupervisesClassroomDto, validate_ids_batch,
};
use crate::modules::classrooms::repo::{internal_queries, supervisor_queries};
use crate::shared::active_period::resolve_active_academic_year_id;

pub(crate) async fn list_active_details(
    pool: &PgPool,
    academic_year_id: Option<Uuid>,
    grade_id: Option<Uuid>,
) -> Result<Vec<ClassroomDetailDto>, AppError> {
    let resolved_year = match academic_year_id {
        Some(id) => Some(id),
        None => resolve_active_academic_year_id(pool).await?,
    };
    internal_queries::list_active_details(pool, resolved_year, grade_id).await
}

pub(crate) async fn list_active_codes(pool: &PgPool) -> Result<Vec<String>, AppError> {
    let resolved_year = resolve_active_academic_year_id(pool).await?;
    internal_queries::list_active_codes(pool, resolved_year).await
}

pub(crate) async fn list_grade_levels(
    pool: &PgPool,
    academic_year_id: Option<Uuid>,
) -> Result<Vec<GradeLevelRefDto>, AppError> {
    let resolved_year = match academic_year_id {
        Some(id) => Some(id),
        None => resolve_active_academic_year_id(pool).await?,
    };
    internal_queries::list_grade_levels(pool, resolved_year).await
}

pub(crate) async fn list_supervised(
    pool: &PgPool,
    employee_id: Uuid,
    semester_id: Uuid,
) -> Result<Vec<SupervisedClassroomDto>, AppError> {
    supervisor_queries::list_supervised(pool, employee_id, semester_id).await
}

pub(crate) async fn supervises(
    pool: &PgPool,
    employee_id: Uuid,
    classroom_id: Uuid,
    semester_id: Uuid,
) -> Result<SupervisesClassroomDto, AppError> {
    let value =
        supervisor_queries::supervises(pool, employee_id, classroom_id, semester_id).await?;
    Ok(SupervisesClassroomDto { supervises: value })
}

pub(crate) async fn find_by_code(
    pool: &PgPool,
    code: &str,
) -> Result<Option<ClassroomSummaryDto>, AppError> {
    let trimmed = code.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    internal_queries::find_by_code(pool, trimmed).await
}

pub(crate) async fn list_details_by_ids(
    pool: &PgPool,
    ids: &[Uuid],
) -> Result<Vec<ClassroomDetailDto>, AppError> {
    let unique = validate_ids_batch(ids)?;
    if unique.is_empty() {
        return Ok(Vec::new());
    }
    internal_queries::list_details_by_ids(pool, &unique).await
}

pub(crate) async fn list_details_by_academic_year(
    pool: &PgPool,
    academic_year_id: Uuid,
) -> Result<Vec<ClassroomDetailDto>, AppError> {
    internal_queries::list_details_by_academic_year(pool, academic_year_id).await
}

pub(crate) async fn find_detail_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<ClassroomDetailDto>, AppError> {
    internal_queries::find_detail_by_id(pool, id).await
}

pub(crate) async fn find_summary_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<ClassroomSummaryDto>, AppError> {
    internal_queries::find_summary_by_id(pool, id).await
}
