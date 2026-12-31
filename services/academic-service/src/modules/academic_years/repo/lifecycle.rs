use service_kit::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::{AcademicYearRow, acquire_active_period_lock};
use crate::modules::academic_years::domain::AcademicYearDto;

async fn check_period(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    semester_id: Uuid,
    previous_year_id: Option<Uuid>,
) -> Result<(), AppError> {
    let active: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM academic_years WHERE is_active AND deleted_at IS NULL")
            .fetch_optional(&mut **tx)
            .await?;
    if active != previous_year_id {
        return Err(AppError::conflict("ACADEMIC_YEAR_CHANGED"));
    }
    let choice: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM semesters WHERE academic_year_id = $1 AND id = $2 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(id)
    .bind(semester_id)
    .fetch_optional(&mut **tx)
    .await?;
    if choice.is_none() {
        return Err(AppError::bad_request("SEMESTER_NOT_IN_ACADEMIC_YEAR"));
    }
    Ok(())
}

async fn find_year_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<AcademicYearRow, AppError> {
    let row: Option<AcademicYearRow> = sqlx::query_as(
        "SELECT id, name, start_year, is_active
         FROM academic_years
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(&mut **tx)
    .await?;
    row.ok_or_else(|| AppError::not_found("ACADEMIC_YEAR_NOT_FOUND"))
}

pub(crate) async fn activate_tx(
    pool: &PgPool,
    id: Uuid,
    semester_id: Uuid,
    previous_year_id: Option<Uuid>,
) -> Result<AcademicYearDto, AppError> {
    let mut tx = pool.begin().await?;
    acquire_active_period_lock(&mut tx).await?;
    find_year_in_tx(&mut tx, id).await?;
    check_period(&mut tx, id, semester_id, previous_year_id).await?;

    sqlx::query(
        "UPDATE academic_years
         SET is_active = false
         WHERE is_active = true AND id <> $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .execute(&mut *tx)
    .await?;

    let activated: AcademicYearRow = sqlx::query_as(
        "UPDATE academic_years
         SET is_active = true
         WHERE id = $1 AND deleted_at IS NULL
         RETURNING id, name, start_year, is_active",
    )
    .bind(id)
    .fetch_one(&mut *tx)
    .await?;

    sqlx::query(
        "UPDATE semesters SET is_active=false WHERE is_active AND id<>$1 AND deleted_at IS NULL",
    )
    .bind(semester_id)
    .execute(&mut *tx)
    .await?;
    sqlx::query("UPDATE semesters SET is_active=true WHERE id=$1")
        .bind(semester_id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(AcademicYearDto::from(activated))
}

pub(crate) async fn deactivate_tx(pool: &PgPool, id: Uuid) -> Result<AcademicYearDto, AppError> {
    let mut tx = pool.begin().await?;
    acquire_active_period_lock(&mut tx).await?;
    let current = find_year_in_tx(&mut tx, id).await?;
    if !current.is_active {
        tx.commit().await?;
        return Ok(AcademicYearDto::from(current));
    }
    let other_active: bool = sqlx::query_scalar(
        "SELECT EXISTS (
             SELECT 1
             FROM academic_years
             WHERE is_active = true AND id <> $1 AND deleted_at IS NULL
         )",
    )
    .bind(id)
    .fetch_one(&mut *tx)
    .await?;
    if !other_active {
        return Err(AppError::bad_request("LAST_ACTIVE_ACADEMIC_YEAR"));
    }
    let row: AcademicYearRow = sqlx::query_as(
        "UPDATE academic_years
         SET is_active = false
         WHERE id = $1 AND deleted_at IS NULL
         RETURNING id, name, start_year, is_active",
    )
    .bind(id)
    .fetch_one(&mut *tx)
    .await?;
    sqlx::query(
        "UPDATE semesters
         SET is_active = false
         WHERE academic_year_id = $1 AND is_active = true AND deleted_at IS NULL",
    )
    .bind(id)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(AcademicYearDto::from(row))
}

pub(crate) async fn soft_delete_tx(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    acquire_active_period_lock(&mut tx).await?;
    let current = find_year_in_tx(&mut tx, id).await?;
    if current.is_active {
        return Err(AppError::bad_request("ACADEMIC_YEAR_ACTIVE"));
    }
    sqlx::query(
        "UPDATE academic_years SET deleted_at = now() WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use http::StatusCode;
    use sqlx::PgPool;
    use uuid::Uuid;

    use super::deactivate_tx;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[sqlx::test(migrations = "./migrations")]
    async fn deactivate_tx_returns_not_found_for_missing_or_deleted_and_ok_for_inactive(
        pool: PgPool,
    ) -> TestResult {
        let missing = deactivate_tx(&pool, Uuid::new_v4())
            .await
            .err()
            .ok_or("expected not found for missing year")?;
        assert_eq!(missing.status_code(), StatusCode::NOT_FOUND);

        let deleted_id: Uuid = sqlx::query_scalar(
            "INSERT INTO academic_years (name, start_year, is_active, deleted_at)
             VALUES ('2023/2024', 2023, false, now())
             RETURNING id",
        )
        .fetch_one(&pool)
        .await?;
        let deleted = deactivate_tx(&pool, deleted_id)
            .await
            .err()
            .ok_or("expected not found for soft-deleted year")?;
        assert_eq!(deleted.status_code(), StatusCode::NOT_FOUND);

        let inactive_id: Uuid = sqlx::query_scalar(
            "INSERT INTO academic_years (name, start_year, is_active)
             VALUES ('2024/2025', 2024, false)
             RETURNING id",
        )
        .fetch_one(&pool)
        .await?;
        let dto = deactivate_tx(&pool, inactive_id).await?;
        assert_eq!(dto.id, inactive_id);
        assert!(!dto.is_active);

        let active_id: Uuid = sqlx::query_scalar(
            "INSERT INTO academic_years (name, start_year, is_active)
             VALUES ('2025/2026', 2025, true)
             RETURNING id",
        )
        .fetch_one(&pool)
        .await?;
        let only_active = deactivate_tx(&pool, active_id)
            .await
            .err()
            .ok_or("expected bad request for only active year")?;
        assert_eq!(only_active.status_code(), StatusCode::BAD_REQUEST);
        Ok(())
    }
}
