use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::school_units::repo::{social_repo, unit_repo};
use crate::modules::school_units::sub_domain::{
    CreateSchoolUnitSocialMediaDto, SchoolUnitSocialMediaItemResponseDto,
    UpdateSchoolUnitSocialMediaDto,
};

pub async fn list(pool: &PgPool) -> Result<Vec<SchoolUnitSocialMediaItemResponseDto>, AppError> {
    let unit_id = require_unit_id(pool).await?;
    social_repo::list_unit_social_links(pool, unit_id).await
}

pub async fn create(
    pool: &PgPool,
    dto: &CreateSchoolUnitSocialMediaDto,
) -> Result<SchoolUnitSocialMediaItemResponseDto, AppError> {
    let unit_id = require_unit_id(pool).await?;
    if !social_repo::social_platform_exists(pool, dto.social_media_id).await? {
        return Err(AppError::not_found("Platform media sosial tidak ditemukan"));
    }
    if social_repo::social_link_exists(pool, unit_id, dto.social_media_id).await? {
        return Err(AppError::conflict(
            "SOCIAL_MEDIA_ALREADY_LINKED",
            "Platform media sosial tersebut sudah ditambahkan",
        ));
    }
    let handle = dto
        .username
        .as_deref()
        .or(dto.url.as_deref())
        .map(str::trim);
    social_repo::create_social_link(pool, unit_id, dto.social_media_id, handle).await
}

pub async fn update(
    pool: &PgPool,
    id: Uuid,
    dto: &UpdateSchoolUnitSocialMediaDto,
) -> Result<SchoolUnitSocialMediaItemResponseDto, AppError> {
    let _ = require_unit_id(pool).await?;
    social_repo::update_social_link(pool, id, &dto.username)
        .await?
        .ok_or_else(|| AppError::not_found("Tautan media sosial tidak ditemukan"))
}

pub async fn remove(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    let _ = require_unit_id(pool).await?;
    if !social_repo::soft_delete_social_link(pool, id).await? {
        return Err(AppError::not_found("Tautan media sosial tidak ditemukan"));
    }
    Ok(())
}

async fn require_unit_id(pool: &PgPool) -> Result<Uuid, AppError> {
    unit_repo::find_active_unit_id(pool).await?.ok_or_else(|| {
        AppError::not_found_code(
            "SCHOOL_UNIT_NOT_SET_UP",
            "Profil sekolah belum diisi. Admin dapat melengkapinya di menu Profil Sekolah.",
        )
    })
}
