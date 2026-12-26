use service_kit::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::accounts::domain::{
    AccountLookupQuery, AccountLookupResponseDto, AccountProfileResponseDto,
    AccountSummaryResponseDto, UserPublicResponseDto,
};

#[derive(FromRow)]
struct AccountSummaryRow {
    id: Uuid,
    username: String,
    last_login_at: Option<jiff_sqlx::Timestamp>,
}

#[derive(FromRow)]
pub struct AccountProfileRow {
    pub id: Uuid,
    pub user_id: Uuid,
    pub name: String,
    pub nik: String,
    pub gender: String,
    pub birth_place: String,
    pub birth_date: jiff_sqlx::Date,
    pub email: Option<String>,
    pub phone: Option<String>,
}

impl From<AccountProfileRow> for AccountProfileResponseDto {
    fn from(r: AccountProfileRow) -> Self {
        Self {
            id: r.id.to_string(),
            user_id: r.user_id.to_string(),
            name: r.name,
            nik: r.nik,
            gender: r.gender,
            birth_place: r.birth_place,
            birth_date: r.birth_date.to_jiff(),
            email: r.email,
            phone: r.phone,
        }
    }
}

#[derive(FromRow)]
pub struct UserPublicRow {
    pub id: Uuid,
    pub username: String,
    pub is_active: bool,
    pub last_login_at: Option<jiff_sqlx::Timestamp>,
    pub created_at: jiff_sqlx::Timestamp,
    pub updated_at: jiff_sqlx::Timestamp,
}

impl From<UserPublicRow> for UserPublicResponseDto {
    fn from(r: UserPublicRow) -> Self {
        Self {
            id: r.id.to_string(),
            username: r.username,
            is_active: r.is_active,
            last_login_at: r.last_login_at.map(jiff_sqlx::Timestamp::to_jiff),
            created_at: r.created_at.to_jiff(),
            updated_at: r.updated_at.to_jiff(),
        }
    }
}

pub async fn username_exists(pool: &PgPool, username: &str) -> Result<bool, AppError> {
    let exists: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM users WHERE lower(username) = lower($1)) OR EXISTS(SELECT 1 FROM profiles WHERE lower(email) = lower($1))")
            .bind(username)
            .fetch_one(pool)
            .await?;
    Ok(exists)
}

pub async fn look_up_accounts(
    pool: &PgPool,
    accounts: &[AccountLookupQuery],
) -> Result<Vec<AccountLookupResponseDto>, AppError> {
    let usernames: Vec<_> = accounts.iter().map(|a| a.username.as_deref()).collect();
    let niks: Vec<_> = accounts.iter().map(|a| a.nik.as_deref()).collect();
    let rows: Vec<(bool, Option<Uuid>)> = sqlx::query_as(
        "SELECT EXISTS(SELECT 1 FROM users WHERE lower(username) = lower(btrim(asked.username)))
                OR EXISTS(SELECT 1 FROM profiles WHERE lower(email) = lower(btrim(asked.username)))
                AS username_taken,
                (SELECT user_id FROM profiles WHERE nik = btrim(asked.nik)) AS nik_owner_id
         FROM unnest($1::text[], $2::text[]) WITH ORDINALITY AS asked(username, nik, position)
         ORDER BY asked.position",
    )
    .bind(usernames)
    .bind(niks)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(username_taken, nik_owner_id)| AccountLookupResponseDto {
            username_taken,
            nik_owner_id,
        })
        .collect())
}

pub async fn user_exists(pool: &PgPool, user_id: Uuid) -> Result<bool, AppError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM users WHERE id = $1 AND deleted_at IS NULL)",
    )
    .bind(user_id)
    .fetch_one(pool)
    .await?;
    Ok(exists)
}

pub async fn find_account_summary(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Option<AccountSummaryResponseDto>, AppError> {
    let row: Option<AccountSummaryRow> = sqlx::query_as(
        "SELECT id, username, last_login_at FROM users WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(|r| AccountSummaryResponseDto {
        id: r.id.to_string(),
        username: r.username,
        last_login_at: r.last_login_at.map(jiff_sqlx::Timestamp::to_jiff),
    }))
}

pub async fn find_account_profile(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Option<AccountProfileResponseDto>, AppError> {
    let row: Option<AccountProfileRow> = sqlx::query_as(
        "SELECT id, user_id, name, nik, gender, birth_place, birth_date, email, phone
         FROM profiles WHERE user_id = $1",
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(Into::into))
}

pub async fn password_targets(
    pool: &PgPool,
    ids: &[Uuid],
) -> Result<Vec<(Uuid, String)>, AppError> {
    Ok(sqlx::query_as(
        "SELECT id, username FROM users WHERE id = ANY($1) AND deleted_at IS NULL ORDER BY id",
    )
    .bind(ids)
    .fetch_all(pool)
    .await?)
}
