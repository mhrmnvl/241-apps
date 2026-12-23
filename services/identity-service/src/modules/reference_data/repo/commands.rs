use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use super::queries::NamedRefRow;
use crate::modules::reference_data::domain::{BloodTypeResponseDto, ReligionResponseDto};

pub async fn create_religion(
    pool: &PgPool,
    name: &str,
    is_active: bool,
) -> Result<ReligionResponseDto, AppError> {
    let row: Result<NamedRefRow, sqlx::Error> = sqlx::query_as(
        "INSERT INTO religions (name, is_active)
         VALUES ($1, $2)
         RETURNING id, name, is_active",
    )
    .bind(name)
    .bind(is_active)
    .fetch_one(pool)
    .await;
    match row {
        Ok(r) => Ok(r.into()),
        Err(err) if is_unique(&err) => Err(AppError::conflict(
            "RELIGION_EXISTS",
            "Nama agama sudah terdaftar",
        )),
        Err(err) => Err(err.into()),
    }
}

pub async fn update_religion(
    pool: &PgPool,
    id: Uuid,
    name: Option<&str>,
    is_active: Option<bool>,
) -> Result<Option<ReligionResponseDto>, AppError> {
    let row: Result<Option<NamedRefRow>, sqlx::Error> = sqlx::query_as(
        "UPDATE religions
         SET name = COALESCE($2, name),
             is_active = COALESCE($3, is_active)
         WHERE id = $1 AND deleted_at IS NULL
         RETURNING id, name, is_active",
    )
    .bind(id)
    .bind(name)
    .bind(is_active)
    .fetch_optional(pool)
    .await;
    match row {
        Ok(opt) => Ok(opt.map(Into::into)),
        Err(err) if is_unique(&err) => Err(AppError::conflict(
            "RELIGION_EXISTS",
            "Nama agama sudah terdaftar",
        )),
        Err(err) => Err(err.into()),
    }
}

pub async fn soft_delete_religion(pool: &PgPool, id: Uuid) -> Result<bool, AppError> {
    let in_use: bool =
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM profiles WHERE religion_id = $1)")
            .bind(id)
            .fetch_one(pool)
            .await?;
    if in_use {
        return Err(AppError::conflict(
            "RELIGION_IN_USE",
            "Agama masih digunakan pada data profil sehingga tidak dapat dihapus",
        ));
    }
    let affected =
        sqlx::query("UPDATE religions SET deleted_at = now(), is_active = false WHERE id = $1 AND deleted_at IS NULL")
            .bind(id)
            .execute(pool)
            .await?
            .rows_affected();
    Ok(affected > 0)
}

pub async fn create_blood_type(
    pool: &PgPool,
    name: &str,
    is_active: bool,
) -> Result<BloodTypeResponseDto, AppError> {
    let row: Result<NamedRefRow, sqlx::Error> = sqlx::query_as(
        "INSERT INTO blood_types (name, is_active)
         VALUES ($1, $2)
         RETURNING id, name, is_active",
    )
    .bind(name)
    .bind(is_active)
    .fetch_one(pool)
    .await;
    match row {
        Ok(r) => Ok(r.into()),
        Err(err) if is_unique(&err) => Err(AppError::conflict(
            "BLOOD_TYPE_EXISTS",
            "Golongan darah sudah terdaftar",
        )),
        Err(err) => Err(err.into()),
    }
}

pub async fn update_blood_type(
    pool: &PgPool,
    id: Uuid,
    name: Option<&str>,
    is_active: Option<bool>,
) -> Result<Option<BloodTypeResponseDto>, AppError> {
    let row: Result<Option<NamedRefRow>, sqlx::Error> = sqlx::query_as(
        "UPDATE blood_types
         SET name = COALESCE($2, name),
             is_active = COALESCE($3, is_active)
         WHERE id = $1 AND deleted_at IS NULL
         RETURNING id, name, is_active",
    )
    .bind(id)
    .bind(name)
    .bind(is_active)
    .fetch_optional(pool)
    .await;
    match row {
        Ok(opt) => Ok(opt.map(Into::into)),
        Err(err) if is_unique(&err) => Err(AppError::conflict(
            "BLOOD_TYPE_EXISTS",
            "Golongan darah sudah terdaftar",
        )),
        Err(err) => Err(err.into()),
    }
}

pub async fn soft_delete_blood_type(pool: &PgPool, id: Uuid) -> Result<bool, AppError> {
    let in_use: bool =
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM profiles WHERE blood_type_id = $1)")
            .bind(id)
            .fetch_one(pool)
            .await?;
    if in_use {
        return Err(AppError::conflict(
            "BLOOD_TYPE_IN_USE",
            "Golongan darah masih digunakan pada data profil sehingga tidak dapat dihapus",
        ));
    }
    let affected = sqlx::query(
        "UPDATE blood_types SET deleted_at = now(), is_active = false WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .execute(pool)
    .await?
    .rows_affected();
    Ok(affected > 0)
}

fn is_unique(err: &sqlx::Error) -> bool {
    matches!(
        err,
        sqlx::Error::Database(db) if db.code().as_deref() == Some("23505")
    )
}
