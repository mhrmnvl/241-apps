use platform_core::error::AppError;
use platform_core::patch::PatchField;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::{address_repo, social_repo};
use crate::modules::school_units::domain::{
    CreateSchoolUnitDto, SchoolUnitDetailResponseDto, UpdateSchoolUnitDto,
};
use crate::modules::school_units::sub_domain::{
    SchoolUnitAddressResponseDto, SchoolUnitSocialMediaDetailDto, SchoolUnitTypeSummaryDto,
};

#[derive(FromRow)]
struct UnitRow {
    id: Uuid,
    type_id: Option<Uuid>,
    type_name: Option<String>,
    name: String,
    surname: String,
    nsm: String,
    npsn: String,
    status: String,
    npwp: String,
    phone: String,
    email: String,
    website: String,
    is_active: bool,
}

pub async fn find_active_unit_id(pool: &PgPool) -> Result<Option<Uuid>, AppError> {
    let id: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM school_units WHERE deleted_at IS NULL ORDER BY id ASC LIMIT 1",
    )
    .fetch_optional(pool)
    .await?;
    Ok(id)
}

pub async fn fetch_first_school_unit_detail(
    pool: &PgPool,
) -> Result<Option<SchoolUnitDetailResponseDto>, AppError> {
    let unit: Option<UnitRow> = sqlx::query_as(
        "SELECT su.id, su.type_id, sut.name AS type_name, su.name, su.surname, su.nsm, su.npsn,
                su.status, su.npwp, su.phone, su.email, su.website, su.is_active
         FROM school_units su
         LEFT JOIN school_unit_types sut ON sut.id = su.type_id
         WHERE su.deleted_at IS NULL
         ORDER BY su.id ASC
         LIMIT 1",
    )
    .fetch_optional(pool)
    .await?;
    let Some(u) = unit else {
        return Ok(None);
    };
    let addresses = address_repo::list_unit_addresses(pool, u.id).await?;
    let social_medias = social_repo::list_unit_socials_detailed(pool, u.id).await?;
    Ok(Some(assemble_detail(u, addresses, social_medias)))
}

pub async fn create_school_unit(
    pool: &PgPool,
    dto: &CreateSchoolUnitDto,
    status: &str,
) -> Result<Uuid, AppError> {
    let res: Result<Uuid, sqlx::Error> = sqlx::query_scalar(
        "INSERT INTO school_units
            (type_id, name, surname, nsm, npsn, status, npwp, phone, email, website, is_active)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, true)
         RETURNING id",
    )
    .bind(dto.type_id)
    .bind(dto.name.trim())
    .bind(dto.surname.trim())
    .bind(dto.nsm.trim())
    .bind(dto.npsn.trim())
    .bind(status)
    .bind(dto.npwp.trim())
    .bind(dto.phone.trim())
    .bind(dto.email.trim())
    .bind(dto.website.trim())
    .fetch_one(pool)
    .await;
    match res {
        Ok(id) => Ok(id),
        Err(err) if is_unique(&err) => Err(AppError::conflict(
            "SCHOOL_UNIT_NPSN_EXISTS",
            "School unit NPSN already exists",
        )),
        Err(err) => Err(err.into()),
    }
}

pub async fn update_school_unit(
    pool: &PgPool,
    id: Uuid,
    dto: &UpdateSchoolUnitDto,
    status: Option<&str>,
) -> Result<(), AppError> {
    let (set_type, type_val) = match dto.type_id {
        PatchField::Unchanged => (false, None),
        PatchField::Clear => (true, None),
        PatchField::Set(v) => (true, Some(v)),
    };
    let res = sqlx::query(
        "UPDATE school_units
         SET type_id = CASE WHEN $2 THEN $3 ELSE type_id END,
             name = COALESCE($4, name),
             surname = COALESCE($5, surname),
             nsm = COALESCE($6, nsm),
             npsn = COALESCE($7, npsn),
             status = COALESCE($8, status),
             npwp = COALESCE($9, npwp),
             phone = COALESCE($10, phone),
             email = COALESCE($11, email),
             website = COALESCE($12, website)
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .bind(set_type)
    .bind(type_val)
    .bind(dto.name.as_deref().map(str::trim))
    .bind(dto.surname.as_deref().map(str::trim))
    .bind(dto.nsm.as_deref().map(str::trim))
    .bind(dto.npsn.as_deref().map(str::trim))
    .bind(status)
    .bind(dto.npwp.as_deref().map(str::trim))
    .bind(dto.phone.as_deref().map(str::trim))
    .bind(dto.email.as_deref().map(str::trim))
    .bind(dto.website.as_deref().map(str::trim))
    .execute(pool)
    .await;
    match res {
        Ok(_) => Ok(()),
        Err(err) if is_unique(&err) => Err(AppError::conflict(
            "SCHOOL_UNIT_NPSN_EXISTS",
            "School unit NPSN already exists",
        )),
        Err(err) => Err(err.into()),
    }
}

fn assemble_detail(
    u: UnitRow,
    addresses: Vec<SchoolUnitAddressResponseDto>,
    social_medias: Vec<SchoolUnitSocialMediaDetailDto>,
) -> SchoolUnitDetailResponseDto {
    let unit_type = match (u.type_id, u.type_name) {
        (Some(tid), Some(name)) => Some(SchoolUnitTypeSummaryDto {
            id: tid.to_string(),
            name,
        }),
        _ => None,
    };
    SchoolUnitDetailResponseDto {
        id: u.id.to_string(),
        type_id: u.type_id.map(|t| t.to_string()),
        unit_type,
        name: u.name,
        surname: u.surname,
        nsm: u.nsm,
        npsn: u.npsn,
        status: u.status,
        npwp: u.npwp,
        phone: u.phone,
        email: u.email,
        website: u.website,
        is_active: u.is_active,
        addresses,
        social_medias,
    }
}

fn is_unique(err: &sqlx::Error) -> bool {
    matches!(
        err,
        sqlx::Error::Database(db) if db.code().as_deref() == Some("23505")
    )
}
