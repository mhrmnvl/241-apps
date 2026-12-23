use std::collections::HashSet;

use platform_core::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use super::commands::map_enrollment_db_err;
use crate::modules::enrollments::domain::Placement;

type StudentSemester = (Uuid, Uuid);

struct Columns {
    students: Vec<Uuid>,
    classrooms: Vec<Uuid>,
    semesters: Vec<Uuid>,
}

fn columns(rows: &[Placement]) -> Columns {
    Columns {
        students: rows.iter().map(|row| row.student_id).collect(),
        classrooms: rows.iter().map(|row| row.classroom_id).collect(),
        semesters: rows.iter().map(|row| row.semester_id).collect(),
    }
}

pub(crate) async fn find_live(
    tx: &mut Transaction<'_, Postgres>,
    rows: &[Placement],
) -> Result<HashSet<StudentSemester>, AppError> {
    let columns = columns(rows);
    let live: Vec<StudentSemester> = sqlx::query_as(
        "SELECT e.student_id, e.semester_id \
         FROM student_enrollments e \
         JOIN UNNEST($1::uuid[], $2::uuid[]) AS r(student_id, semester_id) \
           ON r.student_id = e.student_id AND r.semester_id = e.semester_id \
         WHERE e.deleted_at IS NULL",
    )
    .bind(columns.students)
    .bind(columns.semesters)
    .fetch_all(&mut **tx)
    .await?;
    Ok(live.into_iter().collect())
}

pub(crate) async fn restore(
    tx: &mut Transaction<'_, Postgres>,
    rows: &[Placement],
) -> Result<HashSet<StudentSemester>, AppError> {
    let columns = columns(rows);
    let restored: Vec<StudentSemester> = sqlx::query_as(
        "UPDATE student_enrollments e \
         SET classroom_id = latest.classroom_id, deleted_at = NULL, ended_at = NULL, \
             status = 'ACTIVE' \
         FROM ( \
           SELECT DISTINCT ON (d.student_id, d.semester_id) d.id, r.classroom_id \
           FROM student_enrollments d \
           JOIN UNNEST($1::uuid[], $2::uuid[], $3::uuid[]) \
             AS r(student_id, classroom_id, semester_id) \
             ON r.student_id = d.student_id AND r.semester_id = d.semester_id \
           WHERE d.deleted_at IS NOT NULL \
           ORDER BY d.student_id, d.semester_id, d.deleted_at DESC, d.id ASC \
         ) latest \
         WHERE e.id = latest.id AND e.deleted_at IS NOT NULL \
         RETURNING e.student_id, e.semester_id",
    )
    .bind(columns.students)
    .bind(columns.classrooms)
    .bind(columns.semesters)
    .fetch_all(&mut **tx)
    .await
    .map_err(map_enrollment_db_err)?;
    Ok(restored.into_iter().collect())
}

pub(crate) async fn insert(
    tx: &mut Transaction<'_, Postgres>,
    rows: &[Placement],
) -> Result<HashSet<StudentSemester>, AppError> {
    let columns = columns(rows);
    let inserted: Vec<StudentSemester> = sqlx::query_as(
        "INSERT INTO student_enrollments (student_id, classroom_id, semester_id, status) \
         SELECT r.student_id, r.classroom_id, r.semester_id, 'ACTIVE' \
         FROM UNNEST($1::uuid[], $2::uuid[], $3::uuid[]) \
           AS r(student_id, classroom_id, semester_id) \
         ORDER BY r.student_id, r.semester_id \
         ON CONFLICT (student_id, semester_id) WHERE deleted_at IS NULL DO NOTHING \
         RETURNING student_id, semester_id",
    )
    .bind(columns.students)
    .bind(columns.classrooms)
    .bind(columns.semesters)
    .fetch_all(&mut **tx)
    .await
    .map_err(map_enrollment_db_err)?;
    Ok(inserted.into_iter().collect())
}
