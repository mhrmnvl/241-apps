use platform_core::error::AppError;
use platform_core::patch::PatchField;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::sub_domain::{
    SchoolUnitAddressResponseDto, SchoolUnitSocialMediaDetailDto, SchoolUnitTypeSummaryDto,
};

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SchoolUnitAddressPartsDto {
    pub street: String,
    pub rt: String,
    pub rw: String,
    pub village: String,
    pub district: String,
    pub city: String,
    pub province: String,
    pub postal_code: String,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SchoolUnitSocialMediaItemDto {
    pub name: String,
    pub base_url: String,
    pub username: String,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SchoolUnitProfileResponseDto {
    pub name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub nsm: Option<String>,
    pub npsn: Option<String>,
    pub address: Option<String>,
    pub surname: Option<String>,
    pub status: Option<String>,
    pub type_name: Option<String>,
    pub website: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub address_parts: Option<SchoolUnitAddressPartsDto>,
    pub social_medias: Vec<SchoolUnitSocialMediaItemDto>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SchoolUnitDetailResponseDto {
    pub id: String,
    pub type_id: Option<String>,
    #[serde(rename = "type")]
    pub unit_type: Option<SchoolUnitTypeSummaryDto>,
    pub name: String,
    pub surname: String,
    pub nsm: String,
    pub npsn: String,
    pub status: String,
    pub npwp: String,
    pub phone: String,
    pub email: String,
    pub website: String,
    pub is_active: bool,
    pub addresses: Vec<SchoolUnitAddressResponseDto>,
    pub social_medias: Vec<SchoolUnitSocialMediaDetailDto>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SchoolUnitLetterheadResponseDto {
    pub name: String,
    pub address: String,
    pub nsm: Option<String>,
    pub npsn: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateSchoolUnitDto {
    pub name: String,
    pub surname: String,
    pub nsm: String,
    pub npsn: String,
    pub status: String,
    #[serde(default)]
    pub type_id: Option<Uuid>,
    pub npwp: String,
    pub phone: String,
    pub email: String,
    pub website: String,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSchoolUnitDto {
    pub name: Option<String>,
    pub surname: Option<String>,
    pub nsm: Option<String>,
    pub npsn: Option<String>,
    pub status: Option<String>,
    #[serde(default)]
    #[schema(value_type = Option<Uuid>)]
    pub type_id: PatchField<Uuid>,
    pub npwp: Option<String>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub website: Option<String>,
}

pub fn validate_school_status(raw: &str) -> Result<String, AppError> {
    let up = raw.trim().to_ascii_uppercase();
    if up != "PRIVATE" && up != "PUBLIC" {
        return Err(AppError::bad_request(
            "School status must be PRIVATE or PUBLIC",
        ));
    }
    Ok(up)
}

pub fn format_letterhead_address(addr: Option<&SchoolUnitAddressResponseDto>) -> String {
    let Some(a) = addr else {
        return String::new();
    };
    let street = if a.street.trim().is_empty() {
        String::new()
    } else {
        format!("Jl. {}", a.street.trim())
    };
    let rtrw = if a.rt.trim().is_empty() || a.rw.trim().is_empty() {
        String::new()
    } else {
        format!("RT {}/RW {}", a.rt.trim(), a.rw.trim())
    };
    let parts = [
        street,
        rtrw,
        a.village.trim().to_owned(),
        a.district.trim().to_owned(),
        a.city.trim().to_owned(),
        a.province.trim().to_owned(),
        a.postal_code.trim().to_owned(),
    ];
    parts
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(", ")
}
