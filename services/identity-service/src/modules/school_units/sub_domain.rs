use platform_core::patch::PatchField;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SchoolUnitTypeSummaryDto {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SchoolUnitAddressResponseDto {
    pub id: String,
    pub school_unit_id: Option<String>,
    pub profile_id: Option<String>,
    pub street: String,
    pub rt: String,
    pub rw: String,
    pub village: String,
    pub district: String,
    pub city: String,
    pub province: String,
    pub country: String,
    pub postal_code: String,
    pub is_primary: bool,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub province_code: Option<String>,
    pub regency_code: Option<String>,
    pub district_code: Option<String>,
    pub village_code: Option<String>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SocialMediaPlatformDto {
    pub id: String,
    pub name: String,
    pub base_url: String,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SchoolUnitSocialMediaDetailDto {
    pub id: String,
    pub social_media_id: String,
    pub username: Option<String>,
    pub social_media: SocialMediaPlatformDto,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SchoolUnitSocialMediaItemResponseDto {
    pub id: String,
    pub school_unit_id: String,
    pub social_media_id: String,
    pub username: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateSchoolUnitSocialMediaDto {
    pub social_media_id: Uuid,
    #[serde(default)]
    pub username: Option<String>,
    #[serde(default)]
    pub url: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSchoolUnitSocialMediaDto {
    #[serde(default)]
    pub social_media_id: Option<Uuid>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub username: PatchField<String>,
    #[serde(default)]
    pub url: Option<String>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SchoolUnitTypeItemResponseDto {
    pub id: String,
    pub code: String,
    pub name: String,
    pub is_active: bool,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateSchoolUnitTypeDto {
    pub code: String,
    pub name: String,
    #[serde(default = "default_active")]
    pub is_active: bool,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSchoolUnitTypeDto {
    pub name: String,
    #[serde(default)]
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SchoolUnitTypeDeletedResponseDto {
    pub success: bool,
}

fn default_active() -> bool {
    true
}
