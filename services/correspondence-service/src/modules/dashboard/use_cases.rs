use chrono::Datelike;
use platform_core::error::AppError;
use platform_core::time::today_jakarta;

use crate::modules::categories::domain::validate_year;
use crate::modules::dashboard::domain::DashboardSummary;
use crate::modules::dashboard::repo;
use crate::state::CorrespondenceState;

pub(crate) async fn execute(
    state: &CorrespondenceState,
    requested_year: Option<i32>,
) -> Result<DashboardSummary, AppError> {
    let year = match requested_year {
        Some(value) => validate_year(value)?,
        None => today_jakarta(state.tz).year(),
    };
    repo::fetch_summary(&state.pool, year).await
}
