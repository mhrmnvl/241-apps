use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::{TeachingAssignmentRow, queries};
use crate::modules::teaching_assignments::domain::{
    SKIP_ALREADY_ASSIGNED, SkippedClassroomDto, ValidatedCreateTeachingAssignment,
    ValidatedUpdateTeachingAssignment,
};

pub(crate) struct MultiCreateOutcome {
    pub created_ids: Vec<Uuid>,
    pub skipped: Vec<SkippedClassroomDto>,
}

async fn find_matching_id(
    tx: &mut Transaction<'_, Postgres>,
    employee_id: Uuid,
    classroom_id: Uuid,
    subject_id: Uuid,
    semester_id: Uuid,
    deleted: bool,
) -> Result<Option<Uuid>, AppError> {
    let sql = if deleted {
        "SELECT id FROM teaching_assignments
         WHERE employee_id = $1 AND classroom_id = $2
           AND subject_id = $3 AND semester_id = $4
           AND deleted_at IS NOT NULL
         ORDER BY deleted_at DESC, id ASC LIMIT 1"
    } else {
        "SELECT id FROM teaching_assignments
         WHERE employee_id = $1 AND classroom_id = $2
           AND subject_id = $3 AND semester_id = $4
           AND deleted_at IS NULL LIMIT 1"
    };
    let id: Option<Uuid> = sqlx::query_scalar(sql)
        .bind(employee_id)
        .bind(classroom_id)
        .bind(subject_id)
        .bind(semester_id)
        .fetch_optional(&mut **tx)
        .await?;
    Ok(id)
}

async fn upsert_single_classroom(
    tx: &mut Transaction<'_, Postgres>,
    employee_id: Uuid,
    classroom_id: Uuid,
    subject_id: Uuid,
    semester_id: Uuid,
) -> Result<Option<Uuid>, AppError> {
    if find_matching_id(
        tx,
        employee_id,
        classroom_id,
        subject_id,
        semester_id,
        false,
    )
    .await?
    .is_some()
    {
        return Ok(None);
    }
    if let Some(soft_id) =
        find_matching_id(tx, employee_id, classroom_id, subject_id, semester_id, true).await?
    {
        sqlx::query(
            "UPDATE teaching_assignments SET deleted_at = NULL, passing_score = NULL WHERE id = $1",
        )
        .bind(soft_id)
        .execute(&mut **tx)
        .await?;
        return Ok(Some(soft_id));
    }
    let new_id: Uuid = sqlx::query_scalar(
        "INSERT INTO teaching_assignments (employee_id, classroom_id, subject_id, semester_id)
         VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(employee_id)
    .bind(classroom_id)
    .bind(subject_id)
    .bind(semester_id)
    .fetch_one(&mut **tx)
    .await?;
    Ok(Some(new_id))
}

pub(crate) async fn create_batch_tx(
    pool: &PgPool,
    input: &ValidatedCreateTeachingAssignment,
) -> Result<MultiCreateOutcome, AppError> {
    let mut tx = pool.begin().await?;
    let mut created_ids = Vec::with_capacity(input.classroom_ids.len());
    let mut skipped = Vec::new();
    for &classroom_id in &input.classroom_ids {
        if let Some(id) = upsert_single_classroom(
            &mut tx,
            input.employee_id,
            classroom_id,
            input.subject_id,
            input.semester_id,
        )
        .await?
        {
            created_ids.push(id);
        } else {
            skipped.push(SkippedClassroomDto {
                classroom_id,
                reason: SKIP_ALREADY_ASSIGNED.to_owned(),
            });
        }
    }
    if created_ids.is_empty() {
        tx.rollback().await?;
        return Err(AppError::conflict(
            "DUPLICATE_RECORD",
            "Penugasan mengajar sudah ada untuk semua kelas yang dipilih",
        ));
    }
    tx.commit().await?;
    Ok(MultiCreateOutcome {
        created_ids,
        skipped,
    })
}

pub(crate) async fn update(
    pool: &PgPool,
    id: Uuid,
    input: &ValidatedUpdateTeachingAssignment,
) -> Result<TeachingAssignmentRow, AppError> {
    let updated: Option<Uuid> = sqlx::query_scalar(
        "UPDATE teaching_assignments
         SET employee_id = COALESCE($2, employee_id),
             classroom_id = COALESCE($3, classroom_id),
             subject_id = COALESCE($4, subject_id),
             semester_id = COALESCE($5, semester_id),
             passing_score = CASE WHEN $6 THEN $7 ELSE passing_score END
         WHERE id = $1 AND deleted_at IS NULL
         RETURNING id",
    )
    .bind(id)
    .bind(input.employee_id)
    .bind(input.classroom_id)
    .bind(input.subject_id)
    .bind(input.semester_id)
    .bind(input.passing_score.is_changed())
    .bind(input.passing_score.value().copied())
    .fetch_optional(pool)
    .await?;
    let updated_id =
        updated.ok_or_else(|| AppError::not_found("Penugasan mengajar tidak ditemukan"))?;
    queries::find_by_id(pool, updated_id)
        .await?
        .ok_or_else(|| AppError::not_found("Penugasan mengajar tidak ditemukan"))
}

pub(crate) async fn soft_delete(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    let deleted: Option<Uuid> = sqlx::query_scalar(
        "UPDATE teaching_assignments SET deleted_at = now()
         WHERE id = $1 AND deleted_at IS NULL RETURNING id",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    if deleted.is_none() {
        return Err(AppError::not_found("Penugasan mengajar tidak ditemukan"));
    }
    Ok(())
}
