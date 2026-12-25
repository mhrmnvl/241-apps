use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::students::domain::update_inputs::StoredCodes;
use crate::modules::students::domain::{
    StudentByUserDto, StudentDirectoryItemDto, StudentIssueRef, StudentPublicSummaryDto,
    StudentStatus,
};

#[derive(FromRow)]
struct ByUserRow {
    id: Uuid,
    status: String,
}

#[derive(FromRow)]
struct IssueRefRow {
    id: Uuid,
    user_id: Uuid,
    nis: String,
    grade_id: Option<Uuid>,
}

#[derive(FromRow)]
struct DirectoryRow {
    id: Uuid,
    user_id: Uuid,
    nis: String,
    nisn: String,
    active_classroom_id: Option<Uuid>,
}

#[derive(FromRow)]
struct PublicSummaryRow {
    active_student_count: i64,
    graduated_student_count: i64,
}

pub(crate) async fn find_stored_codes(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<StoredCodes>, AppError> {
    let codes: Option<(String, Option<String>)> = sqlx::query_as(
        "SELECT nisn, previous_school_npsn FROM students WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    Ok(codes.map(|(nisn, previous_school_npsn)| StoredCodes {
        nisn,
        previous_school_npsn,
    }))
}

pub(crate) async fn find_student_id_by_user(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Option<Uuid>, AppError> {
    let id: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM students WHERE user_id = $1 AND deleted_at IS NULL LIMIT 1",
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await?;
    Ok(id)
}

pub(crate) async fn find_by_user(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<StudentByUserDto, AppError> {
    let row = sqlx::query_as::<_, ByUserRow>(
        "SELECT id, status FROM students WHERE user_id = $1 AND deleted_at IS NULL LIMIT 1",
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await?;
    match row {
        None => Ok(StudentByUserDto {
            student_id: None,
            status: None,
        }),
        Some(found) => Ok(StudentByUserDto {
            student_id: Some(found.id),
            status: Some(StudentStatus::parse(&found.status)?),
        }),
    }
}

pub(crate) async fn list_refs_by_ids(
    pool: &PgPool,
    ids: &[Uuid],
) -> Result<Vec<StudentIssueRef>, AppError> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows = sqlx::query_as::<_, IssueRefRow>(
        "SELECT id, user_id, nis, grade_id \
         FROM students \
         WHERE id = ANY($1) AND deleted_at IS NULL \
         ORDER BY id ASC",
    )
    .bind(ids)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|r| StudentIssueRef {
            id: r.id,
            user_id: r.user_id,
            nis: r.nis,
            grade_id: r.grade_id,
        })
        .collect())
}

pub(crate) async fn list_directory(
    pool: &PgPool,
    status: Option<StudentStatus>,
    ids: Option<&[Uuid]>,
) -> Result<Vec<StudentDirectoryItemDto>, AppError> {
    let status_str = status.map(StudentStatus::as_str);
    let rows = sqlx::query_as::<_, DirectoryRow>(
        "SELECT s.id, s.user_id, s.nis, s.nisn, \
                (SELECT e.classroom_id \
                 FROM student_enrollments e \
                 WHERE e.student_id = s.id \
                   AND e.status = 'ACTIVE' \
                   AND e.deleted_at IS NULL \
                 ORDER BY e.enrolled_at DESC, e.id ASC \
                 LIMIT 1) AS active_classroom_id \
         FROM students s \
         WHERE s.deleted_at IS NULL \
           AND ($1::text IS NULL OR s.status = $1) \
           AND ($2::uuid[] IS NULL OR s.id = ANY($2)) \
         ORDER BY s.nis ASC, s.id ASC",
    )
    .bind(status_str)
    .bind(ids)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|r| StudentDirectoryItemDto {
            id: r.id,
            user_id: r.user_id,
            nis: r.nis,
            nisn: r.nisn,
            active_classroom_id: r.active_classroom_id,
        })
        .collect())
}

pub(crate) async fn count_public_summary(
    pool: &PgPool,
) -> Result<StudentPublicSummaryDto, AppError> {
    let row = sqlx::query_as::<_, PublicSummaryRow>(
        "SELECT \
           COUNT(*) FILTER (WHERE status = 'ACTIVE') AS active_student_count, \
           COUNT(*) FILTER (WHERE status = 'GRADUATED') AS graduated_student_count \
         FROM students \
         WHERE deleted_at IS NULL",
    )
    .fetch_one(pool)
    .await?;
    Ok(StudentPublicSummaryDto {
        active_student_count: row.active_student_count,
        graduated_student_count: row.graduated_student_count,
    })
}
