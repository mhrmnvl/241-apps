use service_kit::error::AppError;

use crate::modules::landing::defaults::{default_sections, with_defaults};
use crate::modules::landing::domain::{build_overview, published_sections};
use crate::modules::landing::dto::{LandingDraftOverviewDto, LandingPublishedDto};
use crate::modules::landing::repo;
use crate::state::AdmissionState;

pub(in crate::modules::landing) async fn published(
    state: &AdmissionState,
) -> Result<LandingPublishedDto, AppError> {
    let rows = repo::sections::find_all_sections(&state.pool).await?;
    Ok(with_defaults(
        published_sections(&rows),
        default_sections()?,
    ))
}

pub(in crate::modules::landing) async fn draft(
    state: &AdmissionState,
) -> Result<LandingDraftOverviewDto, AppError> {
    let rows = repo::sections::find_all_sections(&state.pool).await?;
    Ok(LandingDraftOverviewDto::new(
        build_overview(&rows),
        default_sections()?,
    ))
}
