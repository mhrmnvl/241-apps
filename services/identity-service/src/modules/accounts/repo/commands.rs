use jiff::civil::Date;
use jiff_sqlx::ToSqlx;
use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::accounts::domain::{
    AccountProfileResponseDto, ProvisionAccountAddressDto, UserPublicResponseDto,
};
use crate::modules::accounts::repo::queries::{AccountProfileRow, UserPublicRow};

pub struct ProvisionProfileParams<'a> {
    pub name: &'a str,
    pub nik: &'a str,
    pub gender: &'a str,
    pub birth_place: &'a str,
    pub birth_date: Date,
    pub email: Option<&'a str>,
    pub phone: Option<&'a str>,
    pub address: Option<&'a ProvisionAccountAddressDto>,
}

pub async fn provision_account_tx(
    pool: &PgPool,
    username: &str,
    password_hash: &str,
    role_code: Option<&str>,
    profile: Option<&ProvisionProfileParams<'_>>,
) -> Result<Uuid, AppError> {
    let mut tx = pool.begin().await?;
    let user_id: Uuid = sqlx::query_scalar(
        "INSERT INTO users (username, password_hash, is_active) VALUES ($1, $2, true) RETURNING id",
    )
    .bind(username)
    .bind(password_hash)
    .fetch_one(&mut *tx)
    .await?;

    if let Some(code) = role_code {
        let role_id: Option<Uuid> = sqlx::query_scalar("SELECT id FROM roles WHERE code = $1")
            .bind(code)
            .fetch_optional(&mut *tx)
            .await?;
        let rid = role_id.ok_or_else(|| AppError::bad_request("Role tidak ditemukan"))?;
        sqlx::query(
            "INSERT INTO user_roles (user_id, role_id) VALUES ($1, $2) ON CONFLICT DO NOTHING",
        )
        .bind(user_id)
        .bind(rid)
        .execute(&mut *tx)
        .await?;
    }

    if let Some(p) = profile {
        let profile_id: Uuid = sqlx::query_scalar(
            "INSERT INTO profiles (user_id, name, nik, gender, birth_place, birth_date, email, phone)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8) RETURNING id",
        )
        .bind(user_id).bind(p.name).bind(p.nik).bind(p.gender).bind(p.birth_place)
        .bind(p.birth_date.to_sqlx()).bind(p.email).bind(p.phone).fetch_one(&mut *tx).await?;

        if let Some(a) = p.address {
            sqlx::query(
                "INSERT INTO addresses (profile_id, street, rt, rw, village, district, city, province, country, postal_code, is_primary)
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, true)",
            )
            .bind(profile_id).bind(&a.street).bind(&a.rt).bind(&a.rw).bind(&a.village)
            .bind(&a.district).bind(&a.city).bind(&a.province).bind(&a.country)
            .bind(&a.postal_code).execute(&mut *tx).await?;
        }
    }

    tx.commit().await?;
    Ok(user_id)
}

pub async fn set_account_active(
    pool: &PgPool,
    user_id: Uuid,
    is_active: bool,
) -> Result<Option<UserPublicResponseDto>, AppError> {
    let mut tx = pool.begin().await?;
    let row: Option<UserPublicRow> = sqlx::query_as(
        "UPDATE users SET is_active = $1, updated_at = now()
         WHERE id = $2 AND deleted_at IS NULL
         RETURNING id, username, is_active, last_login_at, created_at, updated_at",
    )
    .bind(is_active)
    .bind(user_id)
    .fetch_optional(&mut *tx)
    .await?;
    if row.is_some() && !is_active {
        sqlx::query("UPDATE auth_sessions SET revoked_at = now(), updated_at = now() WHERE user_id = $1 AND revoked_at IS NULL")
            .bind(user_id).execute(&mut *tx).await?;
    }
    tx.commit().await?;
    Ok(row.map(Into::into))
}

pub async fn soft_delete_account(pool: &PgPool, user_id: Uuid) -> Result<bool, AppError> {
    let mut tx = pool.begin().await?;
    let res = sqlx::query(
        "UPDATE users SET is_active = false, deleted_at = now(), updated_at = now()
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(user_id)
    .execute(&mut *tx)
    .await?;
    if res.rows_affected() == 0 {
        return Ok(false);
    }
    sqlx::query("UPDATE auth_sessions SET revoked_at = now(), updated_at = now() WHERE user_id = $1 AND revoked_at IS NULL")
        .bind(user_id).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(true)
}

#[expect(clippy::too_many_arguments, reason = "profile columns for upsert")]
pub async fn upsert_account_profile(
    pool: &PgPool,
    user_id: Uuid,
    name: &str,
    nik: &str,
    gender: &str,
    birth_place: &str,
    birth_date: Date,
    email: Option<&str>,
    phone: Option<&str>,
) -> Result<AccountProfileResponseDto, AppError> {
    let row: AccountProfileRow = sqlx::query_as(
        "INSERT INTO profiles (user_id, name, nik, gender, birth_place, birth_date, email, phone)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
         ON CONFLICT (user_id) DO UPDATE SET
            name = EXCLUDED.name, nik = EXCLUDED.nik, gender = EXCLUDED.gender,
            birth_place = EXCLUDED.birth_place, birth_date = EXCLUDED.birth_date,
            email = EXCLUDED.email, phone = EXCLUDED.phone
         RETURNING id, user_id, name, nik, gender, birth_place, birth_date, email, phone",
    )
    .bind(user_id)
    .bind(name)
    .bind(nik)
    .bind(gender)
    .bind(birth_place)
    .bind(birth_date.to_sqlx())
    .bind(email)
    .bind(phone)
    .fetch_one(pool)
    .await?;
    Ok(row.into())
}

pub async fn assign_role_idempotent(
    pool: &PgPool,
    user_id: Uuid,
    role_code: &str,
) -> Result<(), AppError> {
    let role_id: Uuid = sqlx::query_scalar("SELECT id FROM roles WHERE code = $1")
        .bind(role_code)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| AppError::bad_request("Role tidak ditemukan"))?;
    sqlx::query("INSERT INTO user_roles (user_id, role_id) VALUES ($1, $2) ON CONFLICT DO NOTHING")
        .bind(user_id)
        .bind(role_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn reset_passwords_tx(
    pool: &PgPool,
    updates: &[(Uuid, String)],
) -> Result<Vec<(Uuid, String)>, AppError> {
    let mut tx = pool.begin().await?;
    let mut out = Vec::with_capacity(updates.len());
    for (uid, hash) in updates {
        let ident: Option<String> = sqlx::query_scalar(
            "UPDATE users SET password_hash = $1, updated_at = now()
             WHERE id = $2 AND deleted_at IS NULL RETURNING username",
        )
        .bind(hash)
        .bind(*uid)
        .fetch_optional(&mut *tx)
        .await?;
        if let Some(username) = ident {
            crate::modules::auth::lockout::unlock(&mut tx, *uid, None).await?;
            sqlx::query("UPDATE auth_sessions SET revoked_at = now(), updated_at = now() WHERE user_id = $1 AND revoked_at IS NULL")
                .bind(*uid).execute(&mut *tx).await?;
            out.push((*uid, username));
        }
    }
    tx.commit().await?;
    Ok(out)
}
