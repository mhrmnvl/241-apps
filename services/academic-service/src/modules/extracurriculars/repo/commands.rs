use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::extracurriculars::domain::{ValidatedExtracurricular, ValidatedSchedule};

fn map_write_err(err: sqlx::Error) -> AppError {
    if let sqlx::Error::Database(ref db_err) = err
        && db_err.code().as_deref() == Some("23505")
    {
        return AppError::bad_request("Nama ekstrakurikuler sudah ada");
    }
    AppError::from(err)
}

async fn assert_name_free_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    name: &str,
    exclude_id: Option<Uuid>,
) -> Result<(), AppError> {
    let clash: bool = sqlx::query_scalar(
        "SELECT EXISTS (
             SELECT 1 FROM extracurriculars
             WHERE deleted_at IS NULL
               AND LOWER(name) = LOWER($1)
               AND ($2::uuid IS NULL OR id <> $2)
         )",
    )
    .bind(name)
    .bind(exclude_id)
    .fetch_one(&mut **tx)
    .await?;
    if clash {
        return Err(AppError::bad_request("Nama ekstrakurikuler sudah ada"));
    }
    Ok(())
}

async fn insert_schedules_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    extracurricular_id: Uuid,
    schedules: &[ValidatedSchedule],
) -> Result<(), AppError> {
    if schedules.is_empty() {
        return Ok(());
    }
    let days: Vec<i32> = schedules.iter().map(|s| s.day_of_week).collect();
    let starts: Vec<&str> = schedules.iter().map(|s| s.start_time.as_str()).collect();
    let ends: Vec<&str> = schedules.iter().map(|s| s.end_time.as_str()).collect();
    let places: Vec<Option<&str>> = schedules.iter().map(|s| s.place.as_deref()).collect();

    sqlx::query(
        "INSERT INTO extracurricular_schedules
             (extracurricular_id, day_of_week, start_time, end_time, place)
         SELECT $1, d, st, et, pl
         FROM UNNEST($2::int4[], $3::varchar[], $4::varchar[], $5::varchar[])
              AS t(d, st, et, pl)",
    )
    .bind(extracurricular_id)
    .bind(&days)
    .bind(&starts)
    .bind(&ends)
    .bind(&places)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub(crate) async fn create_tx(
    pool: &PgPool,
    input: &ValidatedExtracurricular,
) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    assert_name_free_in_tx(&mut tx, &input.name, None).await?;
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO extracurriculars (name, description, supervisor_employee_id)
         VALUES ($1, $2, $3)
         RETURNING id",
    )
    .bind(&input.name)
    .bind(&input.description)
    .bind(input.supervisor_employee_id)
    .fetch_one(&mut *tx)
    .await
    .map_err(map_write_err)?;

    insert_schedules_in_tx(&mut tx, id, &input.schedules).await?;
    tx.commit().await?;
    Ok(())
}

pub(crate) async fn update_tx(
    pool: &PgPool,
    id: Uuid,
    input: &ValidatedExtracurricular,
) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    let locked: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM extracurriculars WHERE id = $1 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    if locked.is_none() {
        return Err(AppError::not_found("Ekstrakurikuler tidak ditemukan"));
    }

    assert_name_free_in_tx(&mut tx, &input.name, Some(id)).await?;
    sqlx::query(
        "UPDATE extracurriculars
         SET name = $2,
             description = $3,
             supervisor_employee_id = $4,
             updated_at = now()
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .bind(&input.name)
    .bind(&input.description)
    .bind(input.supervisor_employee_id)
    .execute(&mut *tx)
    .await
    .map_err(map_write_err)?;

    sqlx::query("DELETE FROM extracurricular_schedules WHERE extracurricular_id = $1")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    insert_schedules_in_tx(&mut tx, id, &input.schedules).await?;
    tx.commit().await?;
    Ok(())
}

pub(crate) async fn soft_delete(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    let affected = sqlx::query(
        "UPDATE extracurriculars
         SET deleted_at = now(), updated_at = now()
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .execute(pool)
    .await?
    .rows_affected();
    if affected == 0 {
        return Err(AppError::not_found("Ekstrakurikuler tidak ditemukan"));
    }
    Ok(())
}
