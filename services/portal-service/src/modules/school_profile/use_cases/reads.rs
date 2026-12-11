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
    state
        .public_cache
        .get_or_load("public:school-profile".to_owned(), || async {
            let row = repo::find_default_profile(&state.pool).await?;
            let snapshot = state.school_snapshot.get_snapshot().await;
            Ok(to_public_dto(row.as_ref(), snapshot))
        })
        .await
}
