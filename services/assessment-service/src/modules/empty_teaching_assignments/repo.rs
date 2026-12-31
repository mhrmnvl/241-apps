use std::collections::HashSet;

use service_kit::error::AppError;
use sqlx::types::Json;
use sqlx::{FromRow, PgExecutor, PgPool};
use uuid::Uuid;

use crate::clients::academic_lookup::UnscheduledAssignment;
use crate::shared::classroom_lock::{ClassScope, class_locked, is_class_locked_tx};

#[derive(FromRow)]
pub(super) struct Closure {
    pub classroom_id: Uuid,
    pub semester_id: Uuid,
    pub version: String,
    pub has_other_assignment: bool,
    pub completed: bool,
}

pub(super) async fn find_closure(
    db: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<Option<Closure>, AppError> {
    Ok(sqlx::query_as(
        "SELECT classroom_id, semester_id, version, has_other_assignment, status = 'COMPLETED' AS completed
         FROM teaching_assignment_closures WHERE teaching_assignment_id = $1",
    ).bind(id).fetch_optional(db).await?)
}

pub(super) async fn pending(
    pool: &PgPool,
    semester: Uuid,
) -> Result<Vec<Json<UnscheduledAssignment>>, AppError> {
    Ok(sqlx::query_scalar(
        "SELECT pending_details FROM teaching_assignment_closures
         WHERE semester_id = $1 AND status = 'PENDING' ORDER BY created_at, teaching_assignment_id",
    )
    .bind(semester)
    .fetch_all(pool)
    .await?)
}

pub(super) async fn with_history(
    db: impl PgExecutor<'_>,
    rows: &[UnscheduledAssignment],
    semester: Uuid,
) -> Result<HashSet<Uuid>, AppError> {
    let mut ids = Vec::with_capacity(rows.len());
    let mut classes = Vec::with_capacity(rows.len());
    let mut subjects = Vec::with_capacity(rows.len());
    for row in rows {
        ids.push(row.id);
        classes.push(row.classroom_id);
        subjects.push((!row.has_other_assignment).then_some(row.subject_id));
    }
    let used: Vec<Uuid> = sqlx::query_scalar(
        "SELECT a.id FROM unnest($1::uuid[], $2::uuid[], $3::uuid[]) AS a(id, classroom_id, subject_id)
         WHERE EXISTS (SELECT 1 FROM assessment_weights WHERE teaching_assignment_id = a.id)
            OR EXISTS (SELECT 1 FROM assessment_items WHERE teaching_assignment_id = a.id)
            OR EXISTS (SELECT 1 FROM score_submissions WHERE teaching_assignment_id = a.id)
            OR EXISTS (SELECT 1 FROM rdm_pushes WHERE teaching_assignment_id = a.id)
            OR EXISTS (SELECT 1 FROM exam_scores e WHERE e.classroom_id = a.classroom_id
                       AND e.subject_id = a.subject_id AND e.semester_id = $4)",
    ).bind(ids).bind(classes).bind(subjects).bind(semester).fetch_all(db).await?;
    Ok(used.into_iter().collect())
}

pub(super) async fn published_classes(
    pool: &PgPool,
    enrollments: &[Uuid],
    classrooms: &[Uuid],
) -> Result<HashSet<Uuid>, AppError> {
    let classes: Vec<Uuid> = sqlx::query_scalar(
        "SELECT DISTINCT r.classroom_id FROM unnest($1::uuid[], $2::uuid[]) AS r(id, classroom_id)
         JOIN report_cards c ON c.enrollment_id = r.id WHERE c.is_published AND c.deleted_at IS NULL",
    ).bind(enrollments).bind(classrooms).fetch_all(pool).await?;
    Ok(classes.into_iter().collect())
}

pub(super) async fn close(
    pool: &PgPool,
    row: &UnscheduledAssignment,
    class: &ClassScope,
    actor: Uuid,
) -> Result<Closure, AppError> {
    let mut tx = pool.begin().await?;
    crate::shared::classroom_lock::guard_class_tx(&mut tx, class.classroom_id, class.semester_id)
        .await?;
    sqlx::query(
        "SELECT pg_advisory_xact_lock(hashtextextended('score-assignment:' || $1::uuid::text, 0))",
    )
    .bind(row.id)
    .execute(&mut *tx)
    .await?;
    if let Some(existing) = find_closure(&mut *tx, row.id).await? {
        return Ok(existing);
    }
    let closure = sqlx::query_as(
        "INSERT INTO teaching_assignment_closures
         (teaching_assignment_id, classroom_id, semester_id, subject_id, has_other_assignment,
          version, requested_by_id, status, pending_details)
         VALUES ($1,$2,$3,$4,$5,$6,$7,'PENDING',$8)
         RETURNING classroom_id, semester_id, version, has_other_assignment, false AS completed",
    )
    .bind(row.id)
    .bind(row.classroom_id)
    .bind(row.semester_id)
    .bind(row.subject_id)
    .bind(row.has_other_assignment)
    .bind(&row.version)
    .bind(actor)
    .bind(Json(row))
    .fetch_one(&mut *tx)
    .await?;
    if is_class_locked_tx(&mut tx, class).await? {
        return Err(class_locked());
    }
    if !with_history(&mut *tx, std::slice::from_ref(row), row.semester_id)
        .await?
        .is_empty()
    {
        return Err(AppError::conflict("ASSIGNMENT_NOT_EMPTY"));
    }
    tx.commit().await?;
    Ok(closure)
}

pub(super) async fn finish(
    pool: &PgPool,
    id: Uuid,
    version: &str,
    removed: bool,
) -> Result<Option<Uuid>, AppError> {
    let statement = if removed {
        "UPDATE teaching_assignment_closures SET status = 'COMPLETED', pending_details = NULL
         WHERE teaching_assignment_id = $1 AND version = $2 AND status = 'PENDING' RETURNING requested_by_id"
    } else {
        "DELETE FROM teaching_assignment_closures
         WHERE teaching_assignment_id = $1 AND version = $2 AND status = 'PENDING' RETURNING requested_by_id"
    };
    Ok(sqlx::query_scalar(statement)
        .bind(id)
        .bind(version)
        .fetch_optional(pool)
        .await?)
}
