use service_kit::error::AppError;
use sqlx::{FromRow, PgConnection, PgPool};
use uuid::Uuid;

use super::scope::HAS_SCHEDULE;
use crate::modules::teaching_assignments::domain::{
    RemoveEmptyAssignmentRequest, UnscheduledAssignmentDto,
};

const HAS_OTHER_ASSIGNMENT: &str = "EXISTS (
    SELECT 1 FROM teaching_assignments peer
    WHERE peer.classroom_id = ta.classroom_id AND peer.subject_id = ta.subject_id
      AND peer.semester_id = ta.semester_id AND peer.id <> ta.id AND peer.deleted_at IS NULL
)";

#[derive(FromRow)]
pub(crate) struct UnscheduledAssignmentRow {
    id: Uuid,
    pub employee_id: Uuid,
    classroom_id: Uuid,
    subject_id: Uuid,
    semester_id: Uuid,
    classroom_code: String,
    subject_name: String,
    version: String,
    has_other_assignment: bool,
}

impl UnscheduledAssignmentRow {
    pub(crate) fn into_dto(self, teacher_name: String) -> UnscheduledAssignmentDto {
        UnscheduledAssignmentDto {
            id: self.id,
            classroom_id: self.classroom_id,
            subject_id: self.subject_id,
            semester_id: self.semester_id,
            classroom_code: self.classroom_code,
            subject_name: self.subject_name,
            version: self.version,
            has_other_assignment: self.has_other_assignment,
            teacher_name,
        }
    }
}

pub(crate) async fn find_unscheduled(
    pool: &PgPool,
    semester_id: Uuid,
) -> Result<Vec<UnscheduledAssignmentRow>, AppError> {
    let sql = format!(
        "SELECT ta.id, ta.employee_id, ta.classroom_id, ta.subject_id, ta.semester_id,
                c.code AS classroom_code, subj.name AS subject_name,
                EXTRACT(EPOCH FROM ta.updated_at)::text AS version,
                {HAS_OTHER_ASSIGNMENT} AS has_other_assignment
         FROM teaching_assignments ta
         JOIN classrooms c ON c.id = ta.classroom_id
         JOIN subjects subj ON subj.id = ta.subject_id
         WHERE ta.semester_id = $1 AND ta.deleted_at IS NULL AND NOT {HAS_SCHEDULE}
         ORDER BY length(c.code), c.code, subj.name, ta.id ASC"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(semester_id)
        .fetch_all(pool)
        .await?)
}

async fn lock_assignments(conn: &mut PgConnection, id: Uuid) -> Result<Vec<Uuid>, AppError> {
    Ok(sqlx::query_scalar(
        "SELECT peer.id FROM teaching_assignments ta
         JOIN teaching_assignments peer ON peer.classroom_id = ta.classroom_id
              AND peer.subject_id = ta.subject_id AND peer.semester_id = ta.semester_id
         WHERE ta.id = $1 AND (peer.id = ta.id OR peer.deleted_at IS NULL)
         ORDER BY peer.id ASC FOR UPDATE OF peer",
    )
    .bind(id)
    .fetch_all(conn)
    .await?)
}

pub(crate) async fn remove_empty(
    pool: &PgPool,
    id: Uuid,
    input: &RemoveEmptyAssignmentRequest,
) -> Result<bool, AppError> {
    let mut tx = pool.begin().await?;
    let locked = lock_assignments(&mut tx, id).await?;
    if !locked.contains(&id) {
        return Ok(false);
    }
    let sql = format!(
        "SELECT ta.removed_empty_at IS NOT NULL, {HAS_SCHEDULE}, {HAS_OTHER_ASSIGNMENT}
         FROM teaching_assignments ta
         WHERE ta.id = $1 AND ta.classroom_id = $2 AND ta.semester_id = $3
           AND (ta.removed_empty_at IS NOT NULL OR
                (ta.deleted_at IS NULL AND EXTRACT(EPOCH FROM ta.updated_at)::text = $4))"
    );
    let state: Option<(bool, bool, bool)> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(input.classroom_id)
        .bind(input.semester_id)
        .bind(&input.version)
        .fetch_optional(&mut *tx)
        .await?;
    let Some((removed, scheduled, has_peer)) = state else {
        return Ok(false);
    };
    if removed {
        return Ok(true);
    }
    let allowed =
        !scheduled && has_peer == input.has_other_assignment && has_peer == (locked.len() > 1);
    sqlx::query(
        "UPDATE teaching_assignments
         SET deleted_at = CASE WHEN $2 THEN now() END,
             removed_empty_at = CASE WHEN $2 THEN now() END,
             updated_at = GREATEST(now(), updated_at + INTERVAL '1 microsecond')
         WHERE id = $1",
    )
    .bind(id)
    .bind(allowed)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(allowed)
}
