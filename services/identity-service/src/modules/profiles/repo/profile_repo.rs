use jiff::civil::Date;
use jiff_sqlx::ToSqlx;
use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::profiles::domain::{
    ProfileAvatarFileDto, ProfileRefItemDto, ProfileWithAvatarResponseDto,
};

#[derive(FromRow)]
struct ProfileRow {
    id: Uuid,
    user_id: Uuid,
    username: String,
    is_active: bool,
    name: String,
    nik: String,
    gender: String,
    birth_place: String,
    birth_date: jiff_sqlx::Date,
    email: Option<String>,
    phone: Option<String>,
    marital_status: Option<String>,
    no_kk: Option<String>,
    npwp: Option<String>,
    religion_id: Option<Uuid>,
    religion_name: Option<String>,
    blood_type_id: Option<Uuid>,
    blood_type_name: Option<String>,
    avatar_id: Option<Uuid>,
    avatar_filename: Option<String>,
    avatar_original_name: Option<String>,
    avatar_mime_type: Option<String>,
    avatar_size_bytes: Option<i32>,
    avatar_storage_key: Option<String>,
}

fn build_avatar_dto(r: &ProfileRow) -> Option<ProfileAvatarFileDto> {
    Some(ProfileAvatarFileDto {
        id: r.avatar_id?.to_string(),
        filename: r.avatar_filename.clone()?,
        original_name: r.avatar_original_name.clone()?,
        mime_type: r.avatar_mime_type.clone()?,
        size_bytes: r.avatar_size_bytes?,
        storage_key: r.avatar_storage_key.clone()?,
    })
}

impl From<ProfileRow> for ProfileWithAvatarResponseDto {
    fn from(r: ProfileRow) -> Self {
        let avatar_file = build_avatar_dto(&r);
        let religion = r
            .religion_id
            .zip(r.religion_name)
            .map(|(id, name)| ProfileRefItemDto {
                id: id.to_string(),
                name,
            });
        let blood_type =
            r.blood_type_id
                .zip(r.blood_type_name)
                .map(|(id, name)| ProfileRefItemDto {
                    id: id.to_string(),
                    name,
                });
        Self {
            id: r.id.to_string(),
            user_id: r.user_id.to_string(),
            username: r.username,
            is_active: r.is_active,
            name: r.name,
            nik: r.nik,
            gender: r.gender,
            birth_place: r.birth_place,
            birth_date: r.birth_date.to_jiff(),
            email: r.email,
            phone: r.phone,
            marital_status: r.marital_status,
            no_kk: r.no_kk,
            npwp: r.npwp,
            religion,
            blood_type,
            avatar_file,
            avatar_url: None,
        }
    }
}

pub async fn find_by_user_id(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Option<ProfileWithAvatarResponseDto>, AppError> {
    let row: Option<ProfileRow> = sqlx::query_as(
        "SELECT p.id, p.user_id, u.username, u.is_active, p.name, p.nik, p.gender,
                p.birth_place, p.birth_date, p.email, p.phone, p.marital_status, p.no_kk, p.npwp,
                r.id AS religion_id, r.name AS religion_name,
                b.id AS blood_type_id, b.name AS blood_type_name,
                f.id AS avatar_id, f.filename AS avatar_filename, f.original_name AS avatar_original_name,
                f.mime_type AS avatar_mime_type, f.size_bytes AS avatar_size_bytes, f.storage_key AS avatar_storage_key
         FROM profiles p
         JOIN users u ON u.id = p.user_id
         LEFT JOIN religions r ON r.id = p.religion_id AND r.deleted_at IS NULL
         LEFT JOIN blood_types b ON b.id = p.blood_type_id AND b.deleted_at IS NULL
         LEFT JOIN files f ON f.id = p.avatar_file_id AND f.deleted_at IS NULL
         WHERE p.user_id = $1",
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(Into::into))
}

pub async fn is_field_taken(
    pool: &PgPool,
    column: &str,
    value: &str,
    exclude_user_id: Uuid,
) -> Result<bool, AppError> {
    let sql = match column {
        "nik" => "SELECT EXISTS(SELECT 1 FROM profiles WHERE nik = $1 AND user_id <> $2)",
        "email" => {
            "SELECT EXISTS(SELECT 1 FROM profiles WHERE lower(email) = lower($1) AND user_id <> $2)"
        }
        "phone" => "SELECT EXISTS(SELECT 1 FROM profiles WHERE phone = $1 AND user_id <> $2)",
        _ => return Err(AppError::internal("unsupported profile uniqueness column")),
    };
    let taken: bool = sqlx::query_scalar(sql)
        .bind(value)
        .bind(exclude_user_id)
        .fetch_one(pool)
        .await?;
    Ok(taken)
}

pub async fn reference_exists(pool: &PgPool, table: &str, id: Uuid) -> Result<bool, AppError> {
    let sql = match table {
        "religions" => {
            "SELECT EXISTS(SELECT 1 FROM religions WHERE id = $1 AND deleted_at IS NULL)"
        }
        "blood_types" => {
            "SELECT EXISTS(SELECT 1 FROM blood_types WHERE id = $1 AND deleted_at IS NULL)"
        }
        _ => return Err(AppError::internal("unsupported profile reference table")),
    };
    let exists: bool = sqlx::query_scalar(sql).bind(id).fetch_one(pool).await?;
    Ok(exists)
}

pub struct ProfileUpdateValues {
    pub name: String,
    pub nik: String,
    pub gender: String,
    pub birth_place: String,
    pub birth_date: Date,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub marital_status: Option<String>,
    pub no_kk: Option<String>,
    pub npwp: Option<String>,
    pub religion_id: Option<Uuid>,
    pub blood_type_id: Option<Uuid>,
}

pub async fn save_profile_update(
    pool: &PgPool,
    user_id: Uuid,
    v: &ProfileUpdateValues,
) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE profiles
         SET name = $1, nik = $2, gender = $3, birth_place = $4, birth_date = $5,
             email = $6, phone = $7, marital_status = $8, no_kk = $9, npwp = $10,
             religion_id = $11, blood_type_id = $12
         WHERE user_id = $13",
    )
    .bind(&v.name)
    .bind(&v.nik)
    .bind(&v.gender)
    .bind(&v.birth_place)
    .bind(v.birth_date.to_sqlx())
    .bind(&v.email)
    .bind(&v.phone)
    .bind(&v.marital_status)
    .bind(&v.no_kk)
    .bind(&v.npwp)
    .bind(v.religion_id)
    .bind(v.blood_type_id)
    .bind(user_id)
    .execute(pool)
    .await?;
    Ok(())
}
