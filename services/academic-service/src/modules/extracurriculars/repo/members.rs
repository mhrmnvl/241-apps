use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

async fn replace_members_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    extracurricular_id: Uuid,
    semester_id: Uuid,
    enrollment_ids: &[Uuid],
) -> Result<(), AppError> {
    if enrollment_ids.is_empty() {
        sqlx::query(
            "DELETE FROM extracurricular_members
             WHERE extracurricular_id = $1 AND semester_id = $2",
        )
        .bind(extracurricular_id)
        .bind(semester_id)
        .execute(&mut **tx)
        .await?;
        return Ok(());
    }

    sqlx::query(
        "DELETE FROM extracurricular_members
         WHERE extracurricular_id = $1
           AND semester_id = $2
           AND NOT (enrollment_id = ANY($3))",
    )
    .bind(extracurricular_id)
    .bind(semester_id)
    .bind(enrollment_ids)
    .execute(&mut **tx)
    .await?;

    sqlx::query(
        "INSERT INTO extracurricular_members (extracurricular_id, enrollment_id, semester_id)
         SELECT $1, UNNEST($2::uuid[]), $3
         ON CONFLICT (extracurricular_id, enrollment_id) DO NOTHING",
    )
    .bind(extracurricular_id)
    .bind(enrollment_ids)
    .bind(semester_id)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub(crate) async fn sync_members_tx(
    pool: &PgPool,
    extracurricular_id: Uuid,
    semester_id: Uuid,
    enrollment_ids: &[Uuid],
    required_supervisor_id: Option<Uuid>,
) -> Result<Vec<Uuid>, AppError> {
    let mut tx = pool.begin().await?;
    let locked: Option<(Option<Uuid>,)> = sqlx::query_as(
        "SELECT supervisor_employee_id
         FROM extracurriculars
         WHERE id = $1 AND deleted_at IS NULL
         FOR UPDATE",
    )
    .bind(extracurricular_id)
    .fetch_optional(&mut *tx)
    .await?;

    let (supervisor_id,) =
        locked.ok_or_else(|| AppError::not_found("Ekstrakurikuler tidak ditemukan"))?;

    if let Some(required) = required_supervisor_id
        && supervisor_id != Some(required)
    {
        return Err(AppError::forbidden(
            "Hanya pembina ekstrakurikuler ini yang dapat mengubah anggotanya",
        ));
    }

    replace_members_in_tx(&mut tx, extracurricular_id, semester_id, enrollment_ids).await?;

    let synced: Vec<Uuid> = sqlx::query_scalar(
        "SELECT enrollment_id
         FROM extracurricular_members
         WHERE extracurricular_id = $1 AND semester_id = $2
         ORDER BY enrollment_id ASC",
    )
    .bind(extracurricular_id)
    .bind(semester_id)
    .fetch_all(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(synced)
}
