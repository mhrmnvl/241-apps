use serde::Serialize;
use utoipa::ToSchema;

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
