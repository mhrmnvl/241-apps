use platform_core::error::AppError;
use sqlx::PgPool;

use crate::modules::school_units::domain::{
    SchoolUnitLetterheadResponseDto, format_letterhead_address,
};
use crate::modules::school_units::repo::unit_repo;

pub async fn execute(pool: &PgPool) -> Result<SchoolUnitLetterheadResponseDto, AppError> {
    let detail = unit_repo::fetch_first_school_unit_detail(pool)
        .await?
        .ok_or_else(|| {
            AppError::not_found_code(
                "SCHOOL_UNIT_NOT_SET_UP",
                "Profil sekolah belum diisi. Admin dapat melengkapinya di menu Profil Sekolah.",
            )
        })?;
    let primary = detail
        .addresses
        .iter()
        .find(|a| a.is_primary)
        .or_else(|| detail.addresses.first());
    Ok(SchoolUnitLetterheadResponseDto {
        name: detail.name,
        address: format_letterhead_address(primary),
        nsm: if detail.nsm.is_empty() {
            None
        } else {
            Some(detail.nsm)
        },
        npsn: if detail.npsn.is_empty() {
            None
        } else {
            Some(detail.npsn)
        },
    })
}
