use std::collections::HashMap;

use platform_core::error::AppError;
use platform_core::patch::PatchField;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::modules::reference_data::domain::RegionNodeResponseDto;

const REGION_LEVELS: [&str; 4] = ["PROVINCE", "REGENCY", "DISTRICT", "VILLAGE"];

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ProfileAddressResponseDto {
    pub id: String,
    pub street: String,
    pub rt: String,
    pub rw: String,
    pub village: String,
    pub district: String,
    pub city: String,
    pub province: String,
    pub province_code: Option<String>,
    pub regency_code: Option<String>,
    pub district_code: Option<String>,
    pub village_code: Option<String>,
    pub country: String,
    pub postal_code: String,
    pub is_primary: bool,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateAddressDto {
    pub street: String,
    pub rt: String,
    pub rw: String,
    pub village: String,
    pub district: String,
    pub city: String,
    pub province: String,
    #[serde(default)]
    pub province_code: Option<String>,
    #[serde(default)]
    pub regency_code: Option<String>,
    #[serde(default)]
    pub district_code: Option<String>,
    #[serde(default)]
    pub village_code: Option<String>,
    #[serde(default = "default_country")]
    pub country: String,
    pub postal_code: String,
    #[serde(default)]
    pub is_primary: bool,
    #[serde(default)]
    pub latitude: Option<f64>,
    #[serde(default)]
    pub longitude: Option<f64>,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateAddressDto {
    pub street: Option<String>,
    pub rt: Option<String>,
    pub rw: Option<String>,
    pub village: Option<String>,
    pub district: Option<String>,
    pub city: Option<String>,
    pub province: Option<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub province_code: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub regency_code: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub district_code: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub village_code: PatchField<String>,
    pub country: Option<String>,
    pub postal_code: Option<String>,
    pub is_primary: Option<bool>,
    #[serde(default)]
    #[schema(value_type = Option<f64>)]
    pub latitude: PatchField<f64>,
    #[serde(default)]
    #[schema(value_type = Option<f64>)]
    pub longitude: PatchField<f64>,
}

fn default_country() -> String {
    "Indonesia".to_owned()
}

pub struct CanonicalRegion {
    pub province_code: String,
    pub regency_code: String,
    pub district_code: String,
    pub village_code: String,
    pub province: String,
    pub city: String,
    pub district: String,
    pub village: String,
}

pub fn extract_region_code_tuple(
    fields: [&PatchField<String>; 4],
) -> Result<Option<[String; 4]>, AppError> {
    let provided_count = fields.iter().filter(|f| f.is_changed()).count();
    if provided_count > 0 && provided_count < 4 {
        return Err(incomplete_codes_err());
    }
    let normalized: Vec<Option<String>> = fields
        .iter()
        .map(|f| {
            f.value()
                .map(|s| s.trim().to_owned())
                .filter(|s| !s.is_empty())
        })
        .collect();
    let supplied: Vec<String> = normalized.into_iter().flatten().collect();
    if supplied.is_empty() {
        return Ok(None);
    }
    if supplied.len() != 4 {
        return Err(incomplete_codes_err());
    }
    let arr: [String; 4] = supplied.try_into().map_err(|_| incomplete_codes_err())?;
    Ok(Some(arr))
}

pub fn validate_region_chain(
    codes: &[String; 4],
    rows: &[RegionNodeResponseDto],
) -> Result<CanonicalRegion, AppError> {
    let by_code: HashMap<&str, &RegionNodeResponseDto> =
        rows.iter().map(|r| (r.code.as_str(), r)).collect();
    let mut names = Vec::with_capacity(4);
    for (idx, code) in codes.iter().enumerate() {
        let Some(node) = by_code.get(code.as_str()) else {
            return Err(invalid_chain_err());
        };
        let expected_parent = if idx == 0 {
            None
        } else {
            Some(codes[idx - 1].as_str())
        };
        if node.level != REGION_LEVELS[idx] || node.parent_code.as_deref() != expected_parent {
            return Err(invalid_chain_err());
        }
        names.push(node.name.clone());
    }
    let [province, city, district, village]: [String; 4] =
        names.try_into().map_err(|_| invalid_chain_err())?;
    Ok(CanonicalRegion {
        province_code: codes[0].clone(),
        regency_code: codes[1].clone(),
        district_code: codes[2].clone(),
        village_code: codes[3].clone(),
        province,
        city,
        district,
        village,
    })
}

pub fn any_region_name_changed(
    dto: &UpdateAddressDto,
    current: &ProfileAddressResponseDto,
) -> bool {
    let checks = [
        (dto.province.as_deref(), current.province.as_str()),
        (dto.city.as_deref(), current.city.as_str()),
        (dto.district.as_deref(), current.district.as_str()),
        (dto.village.as_deref(), current.village.as_str()),
    ];
    checks
        .into_iter()
        .any(|(next, cur)| next.is_some_and(|n| n.trim() != cur.trim()))
}

fn incomplete_codes_err() -> AppError {
    AppError::bad_request(
        "Kode wilayah harus lengkap: provinsi, kabupaten/kota, kecamatan, dan desa/kelurahan",
    )
}

fn invalid_chain_err() -> AppError {
    AppError::bad_request("Kode wilayah tidak valid atau tidak berurutan")
}
