use std::collections::{HashMap, HashSet};

use platform_core::error::AppError;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::enrollments::domain::{ClassSeats, FullClass, Placement};
use crate::modules::enrollments::ensure::duplicate_enrollment;
use crate::modules::enrollments::place::{find_full_classes_in_tx, place_in_tx};
use crate::modules::promotions::domain::{
    PromotionAction, PromotionResultDto, PromotionStudentInput,
};
use crate::platform::academic_lookup::ClassroomDetail;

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

pub(crate) struct PromotionMoves<'a> {
    pub source_semester_id: Uuid,
    pub target_semester_id: Uuid,
    pub students: &'a [PromotionStudentInput],
}

type Move<'a> = (Uuid, &'a PromotionStudentInput);

impl PromotionMoves<'_> {
    fn placements(&self, moves: &[Move<'_>]) -> Vec<Placement> {
        moves
            .iter()
            .map(|(_, student)| Placement {
                student_id: student.student_id,
                classroom_id: student.target_classroom_id,
                semester_id: self.target_semester_id,
            })
            .collect()
    }
}

async fn lock_moves_in_tx<'a>(
    tx: &mut Transaction<'_, Postgres>,
    input: &PromotionMoves<'a>,
) -> Result<Vec<Move<'a>>, AppError> {
    let student_ids: Vec<Uuid> = input.students.iter().map(|row| row.student_id).collect();
    let rows: Vec<(Uuid, Uuid, Uuid)> = sqlx::query_as(
        "SELECT e.id, e.student_id, e.classroom_id \
         FROM student_enrollments e \
         JOIN students s ON s.id = e.student_id \
         WHERE e.student_id = ANY($1) AND e.semester_id = $2 \
           AND e.status = 'ACTIVE' AND e.deleted_at IS NULL \
           AND s.status = 'ACTIVE' AND s.deleted_at IS NULL \
           AND NOT EXISTS ( \
             SELECT 1 FROM student_enrollments t \
             WHERE t.student_id = e.student_id AND t.semester_id = $3 AND t.deleted_at IS NULL \
           ) \
         ORDER BY e.student_id \
         FOR UPDATE OF e",
    )
    .bind(student_ids)
    .bind(input.source_semester_id)
    .bind(input.target_semester_id)
    .fetch_all(&mut **tx)
    .await?;
    let mut movable: HashMap<(Uuid, Uuid), Uuid> = rows
        .into_iter()
        .map(|(id, student_id, classroom_id)| ((student_id, classroom_id), id))
        .collect();
    Ok(input
        .students
        .iter()
        .filter_map(|student| {
            let id = movable.remove(&(student.student_id, student.source_classroom_id))?;
            Some((id, student))
        })
        .collect())
}

pub(crate) async fn preview_full_classes(
    pool: &PgPool,
    input: &PromotionMoves<'_>,
    seats: &HashMap<Uuid, ClassSeats>,
) -> Result<Vec<FullClass>, AppError> {
    let mut tx = pool.begin().await?;
    let moves = lock_moves_in_tx(&mut tx, input).await?;
    let full = find_full_classes_in_tx(&mut tx, &input.placements(&moves), seats).await?;
    tx.rollback().await?;
    Ok(full)
}

pub(crate) async fn execute_promotion(
    pool: &PgPool,
    input: &PromotionMoves<'_>,
    classrooms: &HashMap<Uuid, ClassroomDetail>,
) -> Result<PromotionResultDto, AppError> {
    let seats: HashMap<Uuid, ClassSeats> = classrooms
        .iter()
        .map(|(&id, class)| (id, class.clone().into()))
        .collect();
    let mut tx = pool.begin().await?;
    let moves = lock_moves_in_tx(&mut tx, input).await?;
    let outcome = place_in_tx(&mut tx, &input.placements(&moves), Some(&seats)).await?;
    if !outcome.already_enrolled.is_empty() {
        return Err(duplicate_enrollment());
    }
    for (enrollment_id, student) in &moves {
        close_source_in_tx(&mut tx, *enrollment_id, student).await?;
        if let Some(class) = classrooms.get(&student.target_classroom_id) {
            set_grade_in_tx(&mut tx, student.student_id, class.grade_id).await?;
        }
    }
    tx.commit().await?;
    let promoted = moves
        .iter()
        .filter(|(_, student)| student.action == PromotionAction::Promote)
        .count();
    Ok(PromotionResultDto {
        promoted,
        repeated: moves.len() - promoted,
        skipped: input.students.len() - moves.len(),
    })
}

async fn close_source_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    enrollment_id: Uuid,
    student: &PromotionStudentInput,
) -> Result<(), AppError> {
    let (status, note) = match student.action {
        PromotionAction::Promote => ("PROMOTED", None),
        PromotionAction::Repeat => (
            "REPEATED",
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
    .bind(status)
    .bind(note)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

async fn set_grade_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    student_id: Uuid,
    grade_id: Uuid,
) -> Result<(), AppError> {
    sqlx::query("UPDATE students SET grade_id = $2 WHERE id = $1 AND deleted_at IS NULL")
        .bind(student_id)
        .bind(grade_id)
        .execute(&mut **tx)
        .await?;
    Ok(())
}
