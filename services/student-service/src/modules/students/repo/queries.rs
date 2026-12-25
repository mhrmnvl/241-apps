use std::collections::HashMap;

use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::{STUDENT_SELECT_COLS, StudentRow, StudentWithEnrollments};
use crate::modules::students::domain::StudentStatus;

pub(crate) struct ListDbSpec {
    pub status: Option<StudentStatus>,
    pub grade_id: Option<Uuid>,
    pub semester_id: Option<Uuid>,
    pub classroom_id: Option<Uuid>,
}

#[derive(FromRow)]
struct StudentClassroomPair {
    student_id: Uuid,
    classroom_id: Uuid,
}

pub(crate) async fn list_with_enrollments(
    pool: &PgPool,
    spec: &ListDbSpec,
) -> Result<Vec<StudentWithEnrollments>, AppError> {
    let status = spec.status.map(StudentStatus::as_str);
    let sql = format!(
        "SELECT {STUDENT_SELECT_COLS} \
         FROM students s \
         WHERE s.deleted_at IS NULL \
           AND ($1::text IS NULL OR s.status = $1) \
           AND ($2::uuid IS NULL OR s.grade_id = $2) \
           AND ( \
             ($3::uuid IS NULL AND $4::uuid IS NULL) \
             OR EXISTS ( \
               SELECT 1 FROM student_enrollments e \
               WHERE e.student_id = s.id \
                 AND e.deleted_at IS NULL \
                 AND ($3::uuid IS NULL OR e.semester_id = $3) \
                 AND ($4::uuid IS NULL OR e.classroom_id = $4) \
             ) \
           ) \
         ORDER BY s.id ASC"
    );
    let rows = sqlx::query_as::<_, StudentRow>(sqlx::AssertSqlSafe(sql))
        .bind(status)
        .bind(spec.grade_id)
        .bind(spec.semester_id)
        .bind(spec.classroom_id)
        .fetch_all(pool)
        .await?;
    attach_enrollments(pool, rows).await
}

pub(crate) async fn list_by_user_ids(
    pool: &PgPool,
    user_ids: &[Uuid],
) -> Result<Vec<StudentWithEnrollments>, AppError> {
    let sql = format!(
        "SELECT {STUDENT_SELECT_COLS} \
         FROM students s \
         WHERE s.user_id = ANY($1) AND s.deleted_at IS NULL \
         ORDER BY s.id ASC"
    );
    let rows = sqlx::query_as::<_, StudentRow>(sqlx::AssertSqlSafe(sql))
        .bind(user_ids)
        .fetch_all(pool)
        .await?;
    Ok(rows
        .into_iter()
        .map(|student| StudentWithEnrollments {
            student,
            enrollment_classroom_ids: Vec::new(),
        })
        .collect())
}

pub(crate) async fn find_by_id_with_enrollments(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<StudentWithEnrollments>, AppError> {
    let sql =
        format!("SELECT {STUDENT_SELECT_COLS} FROM students WHERE id = $1 AND deleted_at IS NULL");
    let Some(row) = sqlx::query_as::<_, StudentRow>(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await?
    else {
        return Ok(None);
    };
    let mut attached = attach_enrollments(pool, vec![row]).await?;
    Ok(attached.pop())
}

pub(crate) async fn find_by_user_id_with_enrollments(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Option<StudentWithEnrollments>, AppError> {
    let sql = format!(
        "SELECT {STUDENT_SELECT_COLS} FROM students WHERE user_id = $1 AND deleted_at IS NULL"
    );
    let Some(row) = sqlx::query_as::<_, StudentRow>(sqlx::AssertSqlSafe(sql))
        .bind(user_id)
        .fetch_optional(pool)
        .await?
    else {
        return Ok(None);
    };
    let mut attached = attach_enrollments(pool, vec![row]).await?;
    Ok(attached.pop())
}

pub(crate) async fn attach_enrollments(
    pool: &PgPool,
    rows: Vec<StudentRow>,
) -> Result<Vec<StudentWithEnrollments>, AppError> {
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let ids: Vec<Uuid> = rows.iter().map(|r| r.id).collect();
    let pairs = sqlx::query_as::<_, StudentClassroomPair>(
        "SELECT student_id, classroom_id \
         FROM student_enrollments \
         WHERE student_id = ANY($1) AND deleted_at IS NULL \
         ORDER BY student_id ASC, enrolled_at DESC, id ASC",
    )
    .bind(&ids)
    .fetch_all(pool)
    .await?;

    let mut grouped: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
    for pair in pairs {
        grouped
            .entry(pair.student_id)
            .or_default()
            .push(pair.classroom_id);
    }
    Ok(rows
        .into_iter()
        .map(|student| {
            let enrollment_classroom_ids = grouped.remove(&student.id).unwrap_or_default();
            StudentWithEnrollments {
                student,
                enrollment_classroom_ids,
            }
        })
        .collect())
}

pub(crate) async fn find_user_id_by_student_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<Uuid>, AppError> {
    let user_id: Option<Uuid> =
        sqlx::query_scalar("SELECT user_id FROM students WHERE id = $1 AND deleted_at IS NULL")
            .bind(id)
            .fetch_optional(pool)
            .await?;
    Ok(user_id)
}

pub(crate) async fn find_id_by_nis(pool: &PgPool, nis: &str) -> Result<Option<Uuid>, AppError> {
    if nis.is_empty() {
        return Ok(None);
    }
    let id: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM students WHERE nis = $1 AND deleted_at IS NULL LIMIT 1")
            .bind(nis)
            .fetch_optional(pool)
            .await?;
    Ok(id)
}

#[derive(FromRow)]
pub(crate) struct ExistingStudentCodes {
    pub id: Uuid,
    pub nis: String,
    pub nisn: String,
}

pub(crate) async fn find_id_by_nisn(pool: &PgPool, nisn: &str) -> Result<Option<Uuid>, AppError> {
    if nisn.is_empty() {
        return Ok(None);
    }
    let id: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM students WHERE nisn = $1 AND deleted_at IS NULL LIMIT 1",
    )
    .bind(nisn)
    .fetch_optional(pool)
    .await?;
    Ok(id)
}

pub(crate) async fn find_existing_ids_by_nis_or_nisn(
    pool: &PgPool,
    nis_codes: &[String],
    nisn_values: &[String],
) -> Result<Vec<ExistingStudentCodes>, AppError> {
    if nis_codes.is_empty() && nisn_values.is_empty() {
        return Ok(Vec::new());
    }
    let rows = sqlx::query_as::<_, ExistingStudentCodes>(
        "SELECT id, nis, nisn \
         FROM students \
         WHERE deleted_at IS NULL \
           AND ((nis <> '' AND nis = ANY($1)) OR (nisn <> '' AND nisn = ANY($2)))",
    )
    .bind(nis_codes)
    .bind(nisn_values)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}
