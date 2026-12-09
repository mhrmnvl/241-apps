use std::collections::HashMap;

use platform_core::error::AppError;
use sqlx::PgPool;

use crate::modules::letters::domain::{LetterType, UpdateLetterCounterInput};
use crate::modules::letters::repo::LetterCounterRecord;

pub(in crate::modules::letters) async fn list_counters_for_year(
    pool: &PgPool,
    year: i32,
) -> Result<Vec<LetterCounterRecord>, AppError> {
    let scopes: Vec<&str> = LetterType::all()
        .into_iter()
        .map(LetterType::counter_scope)
        .collect();
    let counter_rows: Vec<(String, i32)> = sqlx::query_as(
        "SELECT scope, last_number
         FROM counseling_sequence_counters
         WHERE year = $1 AND scope = ANY($2)",
    )
    .bind(year)
    .bind(&scopes)
    .fetch_all(pool)
    .await?;
    let counter_map: HashMap<String, i32> = counter_rows.into_iter().collect();

    let max_rows: Vec<(String, i32)> = sqlx::query_as(
        "SELECT letter_type, COALESCE(MAX(sequence_number), 0)::int
         FROM counseling_letters
         WHERE letter_year = $1 AND sequence_number IS NOT NULL
         GROUP BY letter_type",
    )
    .bind(year)
    .fetch_all(pool)
    .await?;
    let max_map: HashMap<String, i32> = max_rows.into_iter().collect();

    Ok(LetterType::all()
        .into_iter()
        .map(|letter_type| LetterCounterRecord {
            letter_type,
            year,
            last_number: counter_map
                .get(letter_type.counter_scope())
                .copied()
                .unwrap_or(0),
            max_issued_sequence: max_map.get(letter_type.as_db()).copied().unwrap_or(0),
        })
        .collect())
}

async fn lock_counter_and_max_issued(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    letter_type: LetterType,
    year: i32,
) -> Result<i32, AppError> {
    let scope = letter_type.counter_scope();
    sqlx::query(
        "INSERT INTO counseling_sequence_counters (scope, year, last_number)
         VALUES ($1, $2, 0)
         ON CONFLICT (scope, year) DO NOTHING",
    )
    .bind(scope)
    .bind(year)
    .execute(&mut **tx)
    .await?;
    sqlx::query_scalar::<_, i32>(
        "SELECT last_number FROM counseling_sequence_counters WHERE scope = $1 AND year = $2 FOR UPDATE",
    )
    .bind(scope)
    .bind(year)
    .fetch_one(&mut **tx)
    .await?;
    Ok(sqlx::query_scalar(
        "SELECT COALESCE(MAX(sequence_number), 0)::int
         FROM counseling_letters
         WHERE letter_type = $1 AND letter_year = $2",
    )
    .bind(letter_type.as_db())
    .bind(year)
    .fetch_one(&mut **tx)
    .await?)
}

pub(in crate::modules::letters) async fn set_counter_floor(
    pool: &PgPool,
    input: &UpdateLetterCounterInput,
) -> Result<LetterCounterRecord, AppError> {
    let scope = input.letter_type.counter_scope();
    let mut tx = pool.begin().await?;
    let max_issued = lock_counter_and_max_issued(&mut tx, input.letter_type, input.year).await?;
    if input.last_number < max_issued {
        return Err(AppError::conflict(
            "COUNTER_BELOW_ISSUED",
            format!(
                "Nomor urut tidak boleh lebih kecil dari nomor terbit tertinggi ({max_issued})"
            ),
        ));
    }
    sqlx::query(
        "UPDATE counseling_sequence_counters
         SET last_number = $3
         WHERE scope = $1 AND year = $2",
    )
    .bind(scope)
    .bind(input.year)
    .bind(input.last_number)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(LetterCounterRecord {
        letter_type: input.letter_type,
        year: input.year,
        last_number: input.last_number,
        max_issued_sequence: max_issued,
    })
}
