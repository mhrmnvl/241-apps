use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::StudentParentRow;
use super::queries::{
    find_by_id_in_tx, find_live_link_student_in_tx, live_parent_exists_in_tx,
    live_student_exists_in_tx, pair_exists_in_tx,
};
use crate::modules::student_parents::domain::{
    CreateStudentParentInput, ParentRelation, UpdateStudentParentInput,
};

pub(crate) async fn create(
    pool: &PgPool,
    input: &CreateStudentParentInput,
) -> Result<StudentParentRow, AppError> {
    let is_primary = input.is_primary.unwrap_or(false);
    let mut tx = pool.begin().await?;

    if !live_student_exists_in_tx(&mut tx, input.student_id, is_primary).await? {
        return Err(AppError::not_found(format!(
            "Student with ID {} not found",
            input.student_id
        )));
    }
    if !live_parent_exists_in_tx(&mut tx, input.parent_id).await? {
        return Err(AppError::not_found(format!(
            "Parent with ID {} not found",
            input.parent_id
        )));
    }
    if pair_exists_in_tx(&mut tx, input.student_id, input.parent_id).await? {
        return Err(duplicate_pair_error());
    }
    if is_primary {
        clear_other_primaries(&mut tx, input.student_id, None).await?;
    }

    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO student_parents (student_id, parent_id, relation, is_primary) \
         VALUES ($1, $2, $3, $4) \
         RETURNING id",
    )
    .bind(input.student_id)
    .bind(input.parent_id)
    .bind(input.relation.as_str())
    .bind(is_primary)
    .fetch_one(&mut *tx)
    .await
    .map_err(map_duplicate_pair)?;

    let row = find_by_id_in_tx(&mut tx, id)
        .await?
        .ok_or_else(|| AppError::internal("created student-parent link missing"))?;
    tx.commit().await?;
    Ok(row)
}

pub(crate) async fn update(
    pool: &PgPool,
    id: Uuid,
    input: &UpdateStudentParentInput,
) -> Result<Option<StudentParentRow>, AppError> {
    let mut tx = pool.begin().await?;

    let Some(student_id) = find_live_link_student_in_tx(&mut tx, id).await? else {
        return Ok(None);
    };

    if input.is_primary == Some(true) {
        if !live_student_exists_in_tx(&mut tx, student_id, true).await? {
            return Ok(None);
        }
        clear_other_primaries(&mut tx, student_id, Some(id)).await?;
    }

    let updated: Option<Uuid> = sqlx::query_scalar(
        "UPDATE student_parents sp \
         SET relation = COALESCE($2, sp.relation), \
             is_primary = COALESCE($3, sp.is_primary) \
         WHERE sp.id = $1 \
           AND sp.deleted_at IS NULL \
           AND EXISTS (SELECT 1 FROM students s WHERE s.id = sp.student_id AND s.deleted_at IS NULL) \
           AND EXISTS (SELECT 1 FROM parents p WHERE p.id = sp.parent_id AND p.deleted_at IS NULL) \
         RETURNING sp.id",
    )
    .bind(id)
    .bind(input.relation.map(ParentRelation::as_str))
    .bind(input.is_primary)
    .fetch_optional(&mut *tx)
    .await?;

    if updated.is_none() {
        return Ok(None);
    }

    let row = find_by_id_in_tx(&mut tx, id)
        .await?
        .ok_or_else(|| AppError::internal("updated student-parent link missing"))?;
    tx.commit().await?;
    Ok(Some(row))
}

pub(crate) async fn soft_delete(pool: &PgPool, id: Uuid) -> Result<bool, AppError> {
    let deleted: Option<Uuid> = sqlx::query_scalar(
        "UPDATE student_parents sp \
         SET deleted_at = now() \
         WHERE sp.id = $1 \
           AND sp.deleted_at IS NULL \
           AND EXISTS (SELECT 1 FROM students s WHERE s.id = sp.student_id AND s.deleted_at IS NULL) \
           AND EXISTS (SELECT 1 FROM parents p WHERE p.id = sp.parent_id AND p.deleted_at IS NULL) \
         RETURNING sp.id",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    Ok(deleted.is_some())
}

async fn clear_other_primaries(
    tx: &mut Transaction<'_, Postgres>,
    student_id: Uuid,
    exclude_id: Option<Uuid>,
) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE student_parents \
         SET is_primary = false \
         WHERE student_id = $1 \
           AND is_primary = true \
           AND deleted_at IS NULL \
           AND ($2::uuid IS NULL OR id <> $2)",
    )
    .bind(student_id)
    .bind(exclude_id)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

fn duplicate_pair_error() -> AppError {
    AppError::conflict(
        "STUDENT_PARENT_ALREADY_LINKED",
        "Student and parent are already linked",
    )
}

fn map_duplicate_pair(err: sqlx::Error) -> AppError {
    if let sqlx::Error::Database(ref db_err) = err
        && db_err.code().as_deref() == Some("23505")
        && db_err.constraint() == Some("student_parents_pair_active_key")
    {
        return duplicate_pair_error();
    }
    AppError::from(err)
}
