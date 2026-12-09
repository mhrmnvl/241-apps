use std::collections::{HashMap, HashSet};

use platform_core::error::AppError;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::promotions::domain::{
    PromotionAction, PromotionResultDto, PromotionStudentInput,
};

#[derive(Debug, Clone, FromRow)]
pub(crate) struct ActivePromotionEnrollmentRow {
    pub id: Uuid,
    pub student_id: Uuid,
    pub classroom_id: Uuid,
    pub student_nis: String,
    pub student_user_id: Uuid,
}

pub(crate) async fn list_enrolled_semester_ids(
    pool: &PgPool,
    semester_ids: &[Uuid],
) -> Result<HashSet<Uuid>, AppError> {
    if semester_ids.is_empty() {
        return Ok(HashSet::new());
    }
    let rows: Vec<Uuid> = sqlx::query_scalar(
        "SELECT DISTINCT e.semester_id \
         FROM student_enrollments e \
         JOIN students s ON s.id = e.student_id \
         WHERE e.semester_id = ANY($1) \
           AND e.status = 'ACTIVE' \
           AND e.deleted_at IS NULL \
           AND s.status = 'ACTIVE' \
           AND s.deleted_at IS NULL",
    )
    .bind(semester_ids)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().collect())
}

pub(crate) async fn list_active_enrollments_for_semester(
    pool: &PgPool,
    semester_id: Uuid,
) -> Result<Vec<ActivePromotionEnrollmentRow>, AppError> {
    let rows = sqlx::query_as::<_, ActivePromotionEnrollmentRow>(
        "SELECT e.id, e.student_id, e.classroom_id, \
                s.nis AS student_nis, s.user_id AS student_user_id \
         FROM student_enrollments e \
         JOIN students s ON s.id = e.student_id \
         WHERE e.semester_id = $1 \
           AND e.status = 'ACTIVE' \
           AND e.deleted_at IS NULL \
           AND s.status = 'ACTIVE' \
           AND s.deleted_at IS NULL",
    )
    .bind(semester_id)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub(crate) async fn execute_promotion(
    pool: &PgPool,
    source_semester_id: Uuid,
    target_semester_id: Uuid,
    students: &[PromotionStudentInput],
    grade_id_by_classroom: &HashMap<Uuid, Uuid>,
) -> Result<PromotionResultDto, AppError> {
    let mut ordered: Vec<&PromotionStudentInput> = students.iter().collect();
    ordered.sort_by_key(|student| student.student_id);

    let mut tx = pool.begin().await?;
    let mut promoted = 0usize;
    let mut repeated = 0usize;
    let mut skipped = 0usize;

    for student in ordered {
        match move_student_in_tx(
            &mut tx,
            source_semester_id,
            target_semester_id,
            student,
            grade_id_by_classroom,
        )
        .await?
        {
            MoveOutcome::Promoted => promoted += 1,
            MoveOutcome::Repeated => repeated += 1,
            MoveOutcome::Skipped => skipped += 1,
        }
    }

    tx.commit().await?;
    Ok(PromotionResultDto {
        promoted,
        repeated,
        skipped,
    })
}

enum MoveOutcome {
    Promoted,
    Repeated,
    Skipped,
}

async fn move_student_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    source_semester_id: Uuid,
    target_semester_id: Uuid,
    student: &PromotionStudentInput,
    grade_id_by_classroom: &HashMap<Uuid, Uuid>,
) -> Result<MoveOutcome, AppError> {
    let source_enrollment: Option<Uuid> = sqlx::query_scalar(
        "SELECT e.id \
         FROM student_enrollments e \
         JOIN students s ON s.id = e.student_id \
         WHERE e.student_id = $1 AND e.semester_id = $2 AND e.classroom_id = $3 \
           AND e.status = 'ACTIVE' AND e.deleted_at IS NULL \
           AND s.status = 'ACTIVE' AND s.deleted_at IS NULL \
         FOR UPDATE OF e",
    )
    .bind(student.student_id)
    .bind(source_semester_id)
    .bind(student.source_classroom_id)
    .fetch_optional(&mut **tx)
    .await?;

    let Some(enrollment_id) = source_enrollment else {
        return Ok(MoveOutcome::Skipped);
    };

    let already_in_target: bool = sqlx::query_scalar(
        "SELECT EXISTS( \
           SELECT 1 FROM student_enrollments \
           WHERE student_id = $1 AND semester_id = $2 AND deleted_at IS NULL \
         )",
    )
    .bind(student.student_id)
    .bind(target_semester_id)
    .fetch_one(&mut **tx)
    .await?;

    if already_in_target {
        return Ok(MoveOutcome::Skipped);
    }

    apply_move_in_tx(
        tx,
        enrollment_id,
        target_semester_id,
        student,
        grade_id_by_classroom
            .get(&student.target_classroom_id)
            .copied(),
    )
    .await
}

async fn apply_move_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    enrollment_id: Uuid,
    target_semester_id: Uuid,
    student: &PromotionStudentInput,
    target_grade_id: Option<Uuid>,
) -> Result<MoveOutcome, AppError> {
    let (new_status, outcome, note) = match student.action {
        PromotionAction::Promote => ("PROMOTED", MoveOutcome::Promoted, None),
        PromotionAction::Repeat => (
            "REPEATED",
            MoveOutcome::Repeated,
            student
                .decline_reason
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty()),
        ),
    };

    sqlx::query(
        "UPDATE student_enrollments \
         SET status = $2, ended_at = now(), note = COALESCE($3, note) \
         WHERE id = $1",
    )
    .bind(enrollment_id)
    .bind(new_status)
    .bind(note)
    .execute(&mut **tx)
    .await?;

    sqlx::query(
        "INSERT INTO student_enrollments (student_id, classroom_id, semester_id, status) \
         VALUES ($1, $2, $3, 'ACTIVE')",
    )
    .bind(student.student_id)
    .bind(student.target_classroom_id)
    .bind(target_semester_id)
    .execute(&mut **tx)
    .await?;

    if let Some(grade_id) = target_grade_id {
        sqlx::query("UPDATE students SET grade_id = $2 WHERE id = $1 AND deleted_at IS NULL")
            .bind(student.student_id)
            .bind(grade_id)
            .execute(&mut **tx)
            .await?;
    }

    Ok(outcome)
}
