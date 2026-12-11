use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::categories::domain::{
    CategorySequenceResponse, LetterCategory, LetterLayoutType, UpdateCategoryInput,
    ValidatedCreateCategory,
};
use crate::modules::categories::repo::{CATEGORY_COLS, map_category};

const CODE_ACTIVE_CONSTRAINT: &str = "letter_categories_code_active_key";

fn map_unique_code_err(err: sqlx::Error, code: &str) -> AppError {
    if let sqlx::Error::Database(ref db_err) = err
        && db_err.code().as_deref() == Some("23505")
        && db_err.constraint() == Some(CODE_ACTIVE_CONSTRAINT)
    {
        return AppError::conflict(
            "CATEGORY_CODE_EXISTS",
            format!("Kode kategori \"{code}\" sudah digunakan"),
        );
    }
    AppError::from(err)
}

async fn max_used_sequence(
    tx: &mut Transaction<'_, Postgres>,
    category_id: Uuid,
    year: i32,
) -> Result<i32, AppError> {
    Ok(sqlx::query_scalar(
        "SELECT COALESCE(MAX(sequence_number), 0)
         FROM outgoing_letters
         WHERE category_id = $1
           AND letter_year = $2
           AND status IN ('RESERVED', 'ISSUED', 'VOID')
           AND sequence_number IS NOT NULL",
    )
    .bind(category_id)
    .bind(year)
    .fetch_one(&mut **tx)
    .await?)
}

fn ensure_sequence_not_below_used(last_number: i32, max_used: i32) -> Result<(), AppError> {
    if last_number < max_used {
        return Err(AppError::conflict(
            "SEQUENCE_BELOW_USED",
            format!(
                "Nomor urut ({last_number}) tidak boleh lebih kecil dari nomor terpakai tertinggi ({max_used})"
            ),
        ));
    }
    Ok(())
}

pub(in crate::modules::categories) async fn create(
    pool: &PgPool,
    input: &ValidatedCreateCategory,
) -> Result<LetterCategory, AppError> {
    let sql = format!(
        "INSERT INTO letter_categories (
             name, code, default_layout, number_pattern, sequence_padding,
             description, is_active, sort_order
         ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
         RETURNING {CATEGORY_COLS}"
    );
    let row = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(&input.name)
        .bind(&input.code)
        .bind(input.default_layout.as_db())
        .bind(&input.number_pattern)
        .bind(input.sequence_padding)
        .bind(&input.description)
        .bind(input.is_active)
        .bind(input.sort_order)
        .fetch_one(pool)
        .await
        .map_err(|err| map_unique_code_err(err, &input.code))?;
    map_category(&row)
}

pub(in crate::modules::categories) async fn update(
    pool: &PgPool,
    id: Uuid,
    input: &UpdateCategoryInput,
) -> Result<LetterCategory, AppError> {
    let sql = format!(
        "UPDATE letter_categories
         SET name = COALESCE($2, name),
             code = COALESCE($3, code),
             default_layout = COALESCE($4, default_layout),
             number_pattern = CASE WHEN $5 THEN $6 ELSE number_pattern END,
             sequence_padding = COALESCE($7, sequence_padding),
             description = CASE WHEN $8 THEN $9 ELSE description END,
             is_active = COALESCE($10, is_active),
             sort_order = COALESCE($11, sort_order),
             updated_at = now()
         WHERE id = $1 AND deleted_at IS NULL
         RETURNING {CATEGORY_COLS}"
    );
    let row = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(&input.name)
        .bind(&input.code)
        .bind(input.default_layout.map(LetterLayoutType::as_db))
        .bind(input.number_pattern.is_changed())
        .bind(input.number_pattern.value())
        .bind(input.sequence_padding)
        .bind(input.description.is_changed())
        .bind(input.description.value())
        .bind(input.is_active)
        .bind(input.sort_order)
        .fetch_optional(pool)
        .await
        .map_err(|err| map_unique_code_err(err, input.code.as_deref().unwrap_or_default()))?
        .ok_or_else(|| AppError::not_found("Kategori surat tidak ditemukan"))?;
    map_category(&row)
}

pub(in crate::modules::categories) async fn soft_delete(
    pool: &PgPool,
    id: Uuid,
) -> Result<(String, String), AppError> {
    sqlx::query_as(
        "UPDATE letter_categories
         SET deleted_at = now(), is_active = false, updated_at = now()
         WHERE id = $1 AND deleted_at IS NULL
         RETURNING name, code",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::not_found("Kategori surat tidak ditemukan"))
}

pub(in crate::modules::categories) async fn set_sequence(
    pool: &PgPool,
    category_id: Uuid,
    year: i32,
    last_number: i32,
) -> Result<(String, CategorySequenceResponse), AppError> {
    let mut tx = pool.begin().await?;
    let code: String = sqlx::query_scalar(
        "SELECT code FROM letter_categories WHERE id = $1 AND deleted_at IS NULL FOR SHARE",
    )
    .bind(category_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::not_found("Kategori surat tidak ditemukan"))?;
    let max_used = max_used_sequence(&mut tx, category_id, year).await?;
    ensure_sequence_not_below_used(last_number, max_used)?;
    let saved: i32 = sqlx::query_scalar(
        "INSERT INTO letter_sequence_counters (id, category_id, year, last_number)
         VALUES (gen_random_uuid(), $1, $2, $3)
         ON CONFLICT (category_id, year)
         DO UPDATE SET last_number = EXCLUDED.last_number
         RETURNING last_number",
    )
    .bind(category_id)
    .bind(year)
    .bind(last_number)
    .fetch_one(&mut *tx)
    .await?;
    let post_max_used = max_used_sequence(&mut tx, category_id, year).await?;
    ensure_sequence_not_below_used(saved, post_max_used)?;
    tx.commit().await?;
    Ok((
        code,
        CategorySequenceResponse {
            category_id,
            year,
            last_number: saved,
        },
    ))
}

pub(in crate::modules::categories) async fn allocate_next_sequence(
    tx: &mut Transaction<'_, Postgres>,
    category_id: Uuid,
    year: i32,
) -> Result<i32, AppError> {
    Ok(sqlx::query_scalar(
        "INSERT INTO letter_sequence_counters (id, category_id, year, last_number)
         VALUES (gen_random_uuid(), $1, $2, 1)
         ON CONFLICT (category_id, year)
         DO UPDATE SET last_number = letter_sequence_counters.last_number + 1
         RETURNING last_number",
    )
    .bind(category_id)
    .bind(year)
    .fetch_one(&mut **tx)
    .await?)
}
