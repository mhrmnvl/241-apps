use platform_core::error::AppError;
use sqlx::PgPool;

use crate::modules::school_units::domain::SchoolUnitLetterheadResponseDto;
use crate::modules::school_units::repo;

pub async fn execute(pool: &PgPool) -> Result<SchoolUnitLetterheadResponseDto, AppError> {
    let school = repo::fetch_first_school_profile(pool)
        .await?
        .ok_or_else(|| AppError::not_found("SCHOOL_UNIT_NOT_SET_UP"))?;
    let filled = |value: Option<String>| value.filter(|text| !text.trim().is_empty());
    Ok(SchoolUnitLetterheadResponseDto {
        name: school.name,
        address: school.address.unwrap_or_default(),
        phone: filled(school.phone),
        email: filled(school.email),
        nsm: filled(school.nsm),
        npsn: filled(school.npsn),
    })
}
