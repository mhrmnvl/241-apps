use platform_core::error::AppError;

use crate::modules::landing::domain::{build_overview, published_sections};
use crate::modules::landing::dto::{LandingDraftOverviewDto, LandingPublishedDto};
use crate::modules::landing::repo;
use crate::state::AdmissionState;

pub(in crate::modules::landing) async fn published(
    state: &AdmissionState,
) -> Result<LandingPublishedDto, AppError> {
    let rows = repo::sections::find_all_sections(&state.pool).await?;
    Ok(LandingPublishedDto::from(published_sections(&rows)))
}

pub(in crate::modules::landing) async fn draft(
    state: &AdmissionState,
) -> Result<LandingDraftOverviewDto, AppError> {
    let rows = repo::sections::find_all_sections(&state.pool).await?;
    Ok(LandingDraftOverviewDto::from(build_overview(&rows)))
}
