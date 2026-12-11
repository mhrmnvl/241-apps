use std::collections::HashMap;

use jiff::civil::Date;
use platform_core::error::AppError;
use sqlx::{PgExecutor, PgPool};
use uuid::Uuid;

use super::{WAVE_COLS, WaveDbRow, WaveWithCountDbRow};
use crate::modules::waves::domain::{WaveCapacity, WaveRow, is_wave_full};
use crate::shared::http_utils::escape_like;

pub async fn count_filled_by_wave<'e, E>(
    executor: E,
    wave_ids: &[Uuid],
) -> Result<HashMap<Uuid, i64>, AppError>
where
    E: PgExecutor<'e>,
{
    if wave_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let rows: Vec<(Uuid, i64)> = sqlx::query_as(
        "SELECT a.wave_id, COUNT(*)::bigint \
         FROM admission_applications a \
         JOIN admission_payments p ON p.application_id = a.id \
         WHERE a.wave_id = ANY($1) \
           AND a.deleted_at IS NULL \
           AND a.status <> 'REJECTED' \
           AND p.status = 'VERIFIED' \
         GROUP BY a.wave_id",
    )
    .bind(wave_ids)
    .fetch_all(executor)
    .await?;
    Ok(rows.into_iter().collect())
}

pub async fn is_wave_full_by_id<'e, E>(executor: E, wave_id: Uuid) -> Result<bool, AppError>
where
    E: PgExecutor<'e>,
{
    let row: Option<(i32, i64)> = sqlx::query_as(
        "SELECT w.quota, \
            (SELECT COUNT(*)::bigint \
             FROM admission_applications a \
             JOIN admission_payments p ON p.application_id = a.id \
             WHERE a.wave_id = w.id AND a.deleted_at IS NULL \
               AND a.status <> 'REJECTED' AND p.status = 'VERIFIED') \
         FROM admission_waves w WHERE w.id = $1",
    )
    .bind(wave_id)
    .fetch_optional(executor)
    .await?;
    Ok(row.is_some_and(|(quota, filled_count)| {
        is_wave_full(&WaveCapacity {
            quota,
            filled_count,
        })
    }))
}

pub async fn is_wave_unexpired<'e, E>(
    executor: E,
    wave_id: Uuid,
    today: Date,
) -> Result<bool, AppError>
where
    E: PgExecutor<'e>,
{
    let open: bool = sqlx::query_scalar(
        "SELECT EXISTS( \
             SELECT 1 FROM admission_waves \
             WHERE id = $1 AND deleted_at IS NULL AND end_date >= $2 \
         )",
    )
    .bind(wave_id)
    .bind(jiff_sqlx::Date::from(today))
    .fetch_one(executor)
    .await?;
    Ok(open)
}

pub async fn find_open_wave<'e, E>(
    executor: E,
    wave_id: Uuid,
    today: Date,
) -> Result<Option<WaveRow>, AppError>
where
    E: PgExecutor<'e>,
{
    let sql = format!(
        "SELECT {WAVE_COLS} FROM admission_waves \
         WHERE id = $1 AND is_active = true AND deleted_at IS NULL \
           AND start_date <= $2 AND end_date >= $2"
    );
    let row: Option<WaveDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(wave_id)
        .bind(jiff_sqlx::Date::from(today))
        .fetch_optional(executor)
        .await?;
    Ok(row.map(WaveRow::from))
}

pub async fn find_active_wave(pool: &PgPool, today: Date) -> Result<Option<WaveRow>, AppError> {
    let waves = find_active_open_waves(pool, today).await?;
    let ids: Vec<Uuid> = waves.iter().map(|w| w.id).collect();
    let counts = count_filled_by_wave(pool, &ids).await?;
    Ok(waves.into_iter().find(|wave| {
        let filled_count = counts.get(&wave.id).copied().unwrap_or(0);
        !is_wave_full(&WaveCapacity {
            quota: wave.quota,
            filled_count,
        })
    }))
}

pub(in crate::modules::waves) async fn find_active_open_waves(
    pool: &PgPool,
    today: Date,
) -> Result<Vec<WaveRow>, AppError> {
    let sql = sqlx::AssertSqlSafe(format!(
        "SELECT {WAVE_COLS} FROM admission_waves \
         WHERE is_active = true AND deleted_at IS NULL \
           AND start_date <= $1 AND end_date >= $1 \
         ORDER BY start_date ASC, id ASC"
    ));
    let rows: Vec<WaveDbRow> = sqlx::query_as(sql)
        .bind(jiff_sqlx::Date::from(today))
        .fetch_all(pool)
        .await?;
    Ok(rows.into_iter().map(WaveRow::from).collect())
}

pub(in crate::modules::waves) async fn find_all_paginated(
    pool: &PgPool,
    offset: i64,
    limit: i64,
    search: Option<&str>,
    academic_year_id: Option<Uuid>,
    is_active: Option<bool>,
) -> Result<(Vec<(WaveRow, i64)>, i64), AppError> {
    let pattern = search
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{}%", escape_like(s)));

    let total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*)::bigint FROM admission_waves w \
         WHERE w.deleted_at IS NULL \
           AND ($1::uuid IS NULL OR w.academic_year_id = $1) \
           AND ($2::bool IS NULL OR w.is_active = $2) \
           AND ($3::text IS NULL OR w.name ILIKE $3 ESCAPE '\\' OR w.code ILIKE $3 ESCAPE '\\')",
    )
    .bind(academic_year_id)
    .bind(is_active)
    .bind(pattern.as_deref())
    .fetch_one(pool)
    .await?;

    let sql = "SELECT w.id, w.name, w.code, w.academic_year_id, w.start_date, w.end_date, \
                w.quota, w.registration_fee, w.description, w.is_active, \
                w.last_registration_seq, w.created_at, w.updated_at, \
                (SELECT COUNT(*)::bigint FROM admission_applications a \
                 WHERE a.wave_id = w.id AND a.deleted_at IS NULL) AS applications_count \
         FROM admission_waves w \
         WHERE w.deleted_at IS NULL \
           AND ($1::uuid IS NULL OR w.academic_year_id = $1) \
           AND ($2::bool IS NULL OR w.is_active = $2) \
           AND ($3::text IS NULL OR w.name ILIKE $3 ESCAPE '\\' OR w.code ILIKE $3 ESCAPE '\\') \
         ORDER BY w.start_date DESC, w.id ASC \
         LIMIT $4 OFFSET $5";
    let rows: Vec<WaveWithCountDbRow> = sqlx::query_as(sql)
        .bind(academic_year_id)
        .bind(is_active)
        .bind(pattern.as_deref())
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;

    let items = rows
        .into_iter()
        .map(|r| (WaveRow::from(r.wave), r.applications_count))
        .collect();
    Ok((items, total))
}

pub(in crate::modules::waves) async fn find_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<(WaveRow, i64)>, AppError> {
    let sql = "SELECT w.id, w.name, w.code, w.academic_year_id, w.start_date, w.end_date, \
                w.quota, w.registration_fee, w.description, w.is_active, \
                w.last_registration_seq, w.created_at, w.updated_at, \
                (SELECT COUNT(*)::bigint FROM admission_applications a \
                 WHERE a.wave_id = w.id AND a.deleted_at IS NULL) AS applications_count \
         FROM admission_waves w \
         WHERE w.id = $1 AND w.deleted_at IS NULL";
    let row: Option<WaveWithCountDbRow> = sqlx::query_as(sql).bind(id).fetch_optional(pool).await?;
    Ok(row.map(|r| (WaveRow::from(r.wave), r.applications_count)))
}

pub(in crate::modules::waves) async fn find_by_code(
    pool: &PgPool,
    code: &str,
) -> Result<Option<WaveRow>, AppError> {
    let sql = sqlx::AssertSqlSafe(format!(
        "SELECT {WAVE_COLS} FROM admission_waves WHERE code = $1"
    ));
    let row: Option<WaveDbRow> = sqlx::query_as(sql).bind(code).fetch_optional(pool).await?;
    Ok(row.map(WaveRow::from))
}

#[cfg(test)]
mod tests {

    use sqlx::PgPool;
    use uuid::Uuid;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[sqlx::test(migrations = "./migrations")]
    async fn counts_filled_excluding_rejected_and_finds_active_open_wave(
        pool: PgPool,
    ) -> TestResult {
        let ay_id = Uuid::new_v4();
        let w1 = Uuid::new_v4();
        let w2 = Uuid::new_v4();
        let w_closed = Uuid::new_v4();
        let start = jiff::civil::date(2026, 1, 1);
        let end = jiff::civil::date(2026, 12, 31);
        let past_start = jiff::civil::date(2025, 1, 1);
        let past_end = jiff::civil::date(2025, 12, 31);
        let today = jiff::civil::date(2026, 6, 1);

        sqlx::query(
            "INSERT INTO admission_waves (id, name, code, academic_year_id, start_date, end_date, quota, registration_fee) \
             VALUES ($1, 'W1', 'W1', $4, $5, $6, 1, 100000), ($2, 'W2', 'W2', $4, $5, $6, 5, 100000), ($3, 'Old', 'OLD', $4, $7, $8, 5, 100000)",
        )
        .bind(w1)
        .bind(w2)
        .bind(w_closed)
        .bind(ay_id)
        .bind(jiff_sqlx::Date::from(start))
        .bind(jiff_sqlx::Date::from(end))
        .bind(jiff_sqlx::Date::from(past_start))
        .bind(jiff_sqlx::Date::from(past_end))
        .execute(&pool)
        .await?;

        let u1 = Uuid::new_v4();
        let u2 = Uuid::new_v4();
        let u3 = Uuid::new_v4();
        for (idx, (uid, status, pay)) in [
            (u1, "SUBMITTED", "VERIFIED"),
            (u2, "REJECTED", "VERIFIED"),
            (u3, "SUBMITTED", "PENDING"),
        ]
        .into_iter()
        .enumerate()
        {
            let aid = Uuid::new_v4();
            sqlx::query(
                "INSERT INTO admission_applications (id, user_id, wave_id, registration_number, full_name, status) \
                 VALUES ($1, $2, $3, $4, 'S', $5)",
            )
            .bind(aid)
            .bind(uid)
            .bind(w1)
            .bind(format!("W1-000{idx}"))
            .bind(status)
            .execute(&pool)
            .await?;
            sqlx::query(
                "INSERT INTO admission_payments (application_id, amount, status) VALUES ($1, 100000, $2)",
            )
            .bind(aid)
            .bind(pay)
            .execute(&pool)
            .await?;
        }

        let counts = count_filled_by_wave(&pool, &[w1, w2]).await?;
        assert_eq!(counts.get(&w1).copied().unwrap_or(0), 1);
        assert_eq!(counts.get(&w2).copied().unwrap_or(0), 0);
        assert!(is_wave_full_by_id(&pool, w1).await?);
        assert!(!is_wave_full_by_id(&pool, w2).await?);
        assert!(find_open_wave(&pool, w_closed, today).await?.is_none());

        let picked = find_active_wave(&pool, today).await?.ok_or("active wave")?;
        assert_eq!(picked.id, w2);
        assert!(is_wave_unexpired(&pool, w2, today).await?);
        assert!(!is_wave_unexpired(&pool, w_closed, today).await?);
        sqlx::query("UPDATE admission_waves SET is_active = false WHERE id = $1")
            .bind(w2)
            .execute(&pool)
            .await?;
        assert!(is_wave_unexpired(&pool, w2, today).await?);
        sqlx::query("UPDATE admission_waves SET deleted_at = NOW() WHERE id = $1")
            .bind(w2)
            .execute(&pool)
            .await?;
        assert!(!is_wave_unexpired(&pool, w2, today).await?);
        Ok(())
    }
}
