use jiff::civil::Date;
use jiff_sqlx::ToSqlx;
use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::catalog;
use crate::catalog::sync::sync_catalog;

pub async fn seed_admin<F>(
    pool: &PgPool,
    password: &str,
    reset: bool,
    hash_fn: F,
) -> Result<Uuid, AppError>
where
    F: FnOnce(&str) -> Result<String, AppError>,
{
    if password.len() < 12 {
        return Err(AppError::bad_request(
            "SEED_ADMIN_PASSWORD harus minimal 12 karakter",
        ));
    }
    let password_hash = hash_fn(password)?;
    sync_catalog(pool).await?;

    let mut tx = pool.begin().await?;
    let existing: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM users WHERE identifier = 'admin'")
            .fetch_optional(&mut *tx)
            .await?;

    let user_id = if let Some(id) = existing {
        if reset {
            sqlx::query(
                "UPDATE users
                 SET password_hash = $2, is_active = true, deleted_at = NULL, updated_at = now()
                 WHERE id = $1",
            )
            .bind(id)
            .bind(&password_hash)
            .execute(&mut *tx)
            .await?;
        }
        id
    } else {
        sqlx::query_scalar(
            "INSERT INTO users (identifier, password_hash, is_active, updated_at)
             VALUES ('admin', $1, true, now())
             RETURNING id",
        )
        .bind(&password_hash)
        .fetch_one(&mut *tx)
        .await?
    };

    ensure_admin_profile(&mut tx, user_id).await?;
    link_break_glass_role(&mut tx, user_id).await?;
    tx.commit().await?;
    Ok(user_id)
}

async fn ensure_admin_profile(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    user_id: Uuid,
) -> Result<(), AppError> {
    let exists: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM profiles WHERE user_id = $1)")
            .bind(user_id)
            .fetch_one(&mut **tx)
            .await?;
    if exists {
        return Ok(());
    }
    let birth_date = Date::new(1980, 1, 1)
        .map_err(|_| AppError::internal("invalid default admin birth date"))?;
    sqlx::query(
        "INSERT INTO profiles (user_id, name, nik, gender, birth_place, birth_date, email, phone)
         VALUES ($1, 'Administrator', '0000000000000001', 'MALE', 'Bandung', $2, 'admin@mts241alikhlash.sch.id', '081234567890')",
    )
    .bind(user_id)
    .bind(birth_date.to_sqlx())
    .execute(&mut **tx)
    .await?;
    Ok(())
}

async fn link_break_glass_role(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    user_id: Uuid,
) -> Result<(), AppError> {
    let role_id: Uuid = sqlx::query_scalar("SELECT id FROM roles WHERE code = $1")
        .bind(catalog::break_glass_role_code())
        .fetch_one(&mut **tx)
        .await?;
    sqlx::query(
        "INSERT INTO user_roles (user_id, role_id)
         VALUES ($1, $2)
         ON CONFLICT (user_id, role_id) DO NOTHING",
    )
    .bind(user_id)
    .bind(role_id)
    .execute(&mut **tx)
    .await?;
    Ok(())
}
