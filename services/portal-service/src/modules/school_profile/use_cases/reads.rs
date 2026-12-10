use platform_core::error::AppError;

use super::super::domain::{
    AdminSchoolProfileDto, PublicSchoolProfileDto, to_admin_dto, to_public_dto,
};
use super::super::repo;
use crate::state::PortalState;

pub(crate) async fn get_admin_profile(
    state: &PortalState,
) -> Result<AdminSchoolProfileDto, AppError> {
    let row = repo::find_default_profile(&state.pool).await?;
    let snapshot = state.school_snapshot.get_snapshot().await;
    Ok(to_admin_dto(row.as_ref(), snapshot))
}

pub(crate) async fn get_public_profile(
    state: &PortalState,
) -> Result<PublicSchoolProfileDto, AppError> {
    if let Some(cached) = state.public_cache.get_json("public:school-profile").await
        && let Ok(parsed) = serde_json::from_value::<PublicSchoolProfileDto>(cached)
    {
        return Ok(parsed);
    }
    let row = repo::find_default_profile(&state.pool).await?;
    let snapshot = state.school_snapshot.get_snapshot().await;
    let dto = to_public_dto(row.as_ref(), snapshot);
    if let Ok(json) = serde_json::to_value(&dto) {
        state
            .public_cache
            .insert_json("public:school-profile".to_owned(), json)
            .await;
    }
    Ok(dto)
}
