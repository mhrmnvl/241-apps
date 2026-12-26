use service_kit::error::AppError;
use service_kit::ids::dedup_uuids;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::school_units::repo::{social_repo, unit_repo};
use crate::modules::school_units::sub_domain::{
    ReplaceSocialMediasRequest, SocialMediaChoiceDto, parse_social_media_username,
};

pub async fn list(pool: &PgPool) -> Result<Vec<SocialMediaChoiceDto>, AppError> {
    let unit_id = require_unit_id(pool).await?;
    social_repo::list_choices(pool, unit_id).await
}

pub async fn replace(
    pool: &PgPool,
    req: &ReplaceSocialMediasRequest,
) -> Result<Vec<SocialMediaChoiceDto>, AppError> {
    let unit_id = require_unit_id(pool).await?;
    let sent = dedup_uuids(req.social_medias.iter().map(|item| item.social_media_id));
    if sent.len() != req.social_medias.len() {
        return Err(AppError::bad_request("SOCIAL_MEDIA_REPEATED"));
    }
    let mut ids = Vec::new();
    let mut usernames = Vec::new();
    for item in &req.social_medias {
        let raw = item.username.as_deref().unwrap_or_default();
        if let Some(username) = parse_social_media_username(raw)? {
            ids.push(item.social_media_id);
            usernames.push(username);
        }
    }
    let known = social_repo::count_platforms(pool, &sent).await?;
    if usize::try_from(known).ok() != Some(sent.len()) {
        return Err(AppError::not_found("SOCIAL_MEDIA_PLATFORM_NOT_FOUND"));
    }
    social_repo::replace_unit_social_medias(pool, unit_id, &ids, &usernames).await?;
    social_repo::list_choices(pool, unit_id).await
}

async fn require_unit_id(pool: &PgPool) -> Result<Uuid, AppError> {
    unit_repo::find_active_unit_id(pool)
        .await?
        .ok_or_else(|| AppError::not_found("SCHOOL_UNIT_NOT_SET_UP"))
}
