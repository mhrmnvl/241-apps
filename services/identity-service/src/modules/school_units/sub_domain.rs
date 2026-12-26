use serde::{Deserialize, Serialize};
use service_kit::error::AppError;
use sqlx::FromRow;
use utoipa::ToSchema;
use uuid::Uuid;

const MAX_SOCIAL_MEDIA_USERNAME: usize = 100;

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

#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SchoolUnitSocialMediaDto {
    pub name: String,
    pub base_url: String,
    pub username: String,
}

#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SocialMediaChoiceDto {
    pub social_media_id: Uuid,
    pub name: String,
    pub base_url: String,
    pub username: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SaveSocialMediaDto {
    pub social_media_id: Uuid,
    pub username: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ReplaceSocialMediasRequest {
    pub social_medias: Vec<SaveSocialMediaDto>,
}

pub fn parse_social_media_username(raw: &str) -> Result<Option<String>, AppError> {
    let username = raw.trim().trim_start_matches('@');
    if username.is_empty() {
        return Ok(None);
    }
    let is_allowed = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-');
    if username.len() > MAX_SOCIAL_MEDIA_USERNAME || !username.chars().all(is_allowed) {
        return Err(AppError::bad_request("SOCIAL_MEDIA_USERNAME_INVALID"));
    }
    Ok(Some(username.to_owned()))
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

fn default_active() -> bool {
    true
}
