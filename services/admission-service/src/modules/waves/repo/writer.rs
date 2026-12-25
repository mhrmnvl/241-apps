use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use super::{WAVE_COLS, WaveDbRow, WaveRepoInput};
use crate::modules::waves::domain::WaveRow;

fn map_wave_write_err(err: sqlx::Error, code: &str) -> AppError {
    if let sqlx::Error::Database(ref db_err) = err
        && db_err.code().as_deref() == Some("23505")
    {
        return AppError::conflict("DUPLICATE_WAVE_CODE").with("waveCode", code);
    }
    AppError::from(err)
}

pub(in crate::modules::waves) async fn create_wave(
    pool: &PgPool,
    input: &WaveRepoInput,
) -> Result<WaveRow, AppError> {
    let sql = format!(
        "INSERT INTO admission_waves \
            (id, name, code, academic_year_id, start_date, end_date, quota, registration_fee, description, is_active, last_registration_seq) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, \
             COALESCE((SELECT MAX(last_registration_seq) FROM admission_waves WHERE code = $3), 0)) \
         RETURNING {WAVE_COLS}"
    );
    let row: WaveDbRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(Uuid::new_v4())
        .bind(&input.name)
        .bind(&input.code)
        .bind(input.academic_year_id)
        .bind(jiff_sqlx::Date::from(input.start_date))
        .bind(jiff_sqlx::Date::from(input.end_date))
        .bind(input.quota)
        .bind(input.registration_fee)
        .bind(input.description.as_deref())
        .bind(input.is_active)
        .fetch_one(pool)
        .await
        .map_err(|err| map_wave_write_err(err, &input.code))?;
    Ok(WaveRow::from(row))
}

pub(in crate::modules::waves) async fn update_wave(
    pool: &PgPool,
    id: Uuid,
    input: &WaveRepoInput,
) -> Result<WaveRow, AppError> {
    let sql = format!(
        "UPDATE admission_waves \
         SET name = $2, code = $3, academic_year_id = $4, start_date = $5, end_date = $6, \
             quota = $7, registration_fee = $8, description = $9, is_active = $10, updated_at = NOW(), \
             last_registration_seq = GREATEST(last_registration_seq, \
                 (SELECT MAX(other.last_registration_seq) FROM admission_waves other WHERE other.code = $3)) \
         WHERE id = $1 AND deleted_at IS NULL \
         RETURNING {WAVE_COLS}"
    );
    let row: WaveDbRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(&input.name)
        .bind(&input.code)
        .bind(input.academic_year_id)
        .bind(jiff_sqlx::Date::from(input.start_date))
        .bind(jiff_sqlx::Date::from(input.end_date))
        .bind(input.quota)
        .bind(input.registration_fee)
        .bind(input.description.as_deref())
        .bind(input.is_active)
        .fetch_one(pool)
        .await
        .map_err(|err| map_wave_write_err(err, &input.code))?;
    Ok(WaveRow::from(row))
}

pub(in crate::modules::waves) async fn soft_delete_wave(
    pool: &PgPool,
    id: Uuid,
) -> Result<WaveRow, AppError> {
    let mut tx = pool.begin().await?;
    let locked: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM admission_waves WHERE id = $1 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    if locked.is_none() {
        return Err(AppError::not_found("WAVE_NOT_FOUND"));
    }

    let has_applicants: bool = sqlx::query_scalar(
        "SELECT EXISTS( \
            SELECT 1 FROM admission_applications \
            WHERE wave_id = $1 AND deleted_at IS NULL \
        )",
    )
    .bind(id)
    .fetch_one(&mut *tx)
    .await?;
    if has_applicants {
        return Err(AppError::conflict("WAVE_HAS_APPLICANTS"));
    }

    let sql = format!(
        "UPDATE admission_waves \
         SET deleted_at = NOW(), is_active = false, updated_at = NOW() \
         WHERE id = $1 AND deleted_at IS NULL \
         RETURNING {WAVE_COLS}"
    );
    let row: WaveDbRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(WaveRow::from(row))
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use sqlx::PgPool;
    use uuid::Uuid;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    async fn insert_test_wave(pool: &PgPool, code: &str) -> Result<Uuid, sqlx::Error> {
        let id = Uuid::new_v4();
        let start = jiff::civil::date(2026, 1, 1);
        let end = jiff::civil::date(2026, 12, 31);
        sqlx::query(
            "INSERT INTO admission_waves (id, name, code, academic_year_id, start_date, end_date, quota, registration_fee) \
             VALUES ($1, $2, $2, $3, $4, $5, 10, 100000)",
        )
        .bind(id)
        .bind(code)
        .bind(Uuid::new_v4())
        .bind(jiff_sqlx::Date::from(start))
        .bind(jiff_sqlx::Date::from(end))
        .execute(pool)
        .await?;
        Ok(id)
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn soft_delete_wave_rejects_applicants_and_deletes_empty(pool: PgPool) -> TestResult {
        let occupied = insert_test_wave(&pool, "WD1").await?;
        let empty = insert_test_wave(&pool, "WD2").await?;
        sqlx::query(
            "INSERT INTO admission_applications (user_id, wave_id, registration_number, full_name) \
             VALUES ($1, $2, 'WD1-0001', 'Santri')",
        )
        .bind(Uuid::new_v4())
        .bind(occupied)
        .execute(&pool)
        .await?;

        let err = soft_delete_wave(&pool, occupied)
            .await
            .err()
            .ok_or("expected 409")?;
        assert_eq!(err.status_code(), axum::http::StatusCode::CONFLICT);
        soft_delete_wave(&pool, empty).await?;
        let again = soft_delete_wave(&pool, empty)
            .await
            .err()
            .ok_or("expected 404")?;
        assert_eq!(again.status_code(), axum::http::StatusCode::NOT_FOUND);
        Ok(())
    }

    fn wave_input(code: &str) -> WaveRepoInput {
        WaveRepoInput {
            name: code.to_owned(),
            code: code.to_owned(),
            academic_year_id: Uuid::new_v4(),
            start_date: jiff::civil::date(2027, 1, 1),
            end_date: jiff::civil::date(2027, 6, 30),
            quota: 10,
            registration_fee: 100_000,
            description: None,
            is_active: true,
        }
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn a_reused_wave_code_continues_the_registration_numbers(pool: PgPool) -> TestResult {
        let old = insert_test_wave(&pool, "G01").await?;
        sqlx::query("UPDATE admission_waves SET last_registration_seq = 7 WHERE id = $1")
            .bind(old)
            .execute(&pool)
            .await?;
        assert!(create_wave(&pool, &wave_input("G01")).await.is_err());
        soft_delete_wave(&pool, old).await?;

        let reused = create_wave(&pool, &wave_input("G01")).await?;
        assert_eq!(reused.last_registration_seq, 7);
        let kept = update_wave(&pool, reused.id, &wave_input("G01")).await?;
        assert_eq!(kept.last_registration_seq, 7);

        soft_delete_wave(&pool, reused.id).await?;
        let other = create_wave(&pool, &wave_input("G02")).await?;
        assert_eq!(other.last_registration_seq, 0);
        let renamed = update_wave(&pool, other.id, &wave_input("G01")).await?;
        assert_eq!(renamed.last_registration_seq, 7);
        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn soft_delete_wave_waits_for_row_lock_before_checking_applicants(
        pool: PgPool,
    ) -> TestResult {
        let wave_id = insert_test_wave(&pool, "WDLOCK").await?;
        let mut lock_tx = pool.begin().await?;
        sqlx::query("SELECT id FROM admission_waves WHERE id = $1 FOR UPDATE")
            .bind(wave_id)
            .fetch_one(&mut *lock_tx)
            .await?;

        let pool_clone = pool.clone();
        let delete_task = tokio::spawn(async move { soft_delete_wave(&pool_clone, wave_id).await });
        tokio::time::sleep(Duration::from_millis(50)).await;
        sqlx::query(
            "INSERT INTO admission_applications (user_id, wave_id, registration_number, full_name) \
             VALUES ($1, $2, 'WDLOCK-0001', 'Concurrent')",
        )
        .bind(Uuid::new_v4())
        .bind(wave_id)
        .execute(&mut *lock_tx)
        .await?;
        lock_tx.commit().await?;

        let res = delete_task.await?;
        let err = res
            .err()
            .ok_or("expected 409 after concurrent registration")?;
        assert_eq!(err.status_code(), axum::http::StatusCode::CONFLICT);
        let deleted_at: Option<jiff_sqlx::Timestamp> =
            sqlx::query_scalar("SELECT deleted_at FROM admission_waves WHERE id = $1")
                .bind(wave_id)
                .fetch_one(&pool)
                .await?;
        assert_eq!(deleted_at, None);
        Ok(())
    }
}
