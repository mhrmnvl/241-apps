use jiff::tz::TimeZone;
use platform_core::error::AppError;
use platform_core::time::today_jakarta;
use sqlx::PgPool;

use crate::modules::dashboard::domain::{AssetDashboardDto, LoanDashboardDto};
use crate::modules::dashboard::repo;

pub(super) async fn get_asset_dashboard(pool: &PgPool) -> Result<AssetDashboardDto, AppError> {
    repo::fetch_asset_dashboard(pool).await
}

pub(super) async fn get_loan_dashboard(
    pool: &PgPool,
    tz: &TimeZone,
) -> Result<LoanDashboardDto, AppError> {
    let today = today_jakarta(tz);
    repo::fetch_loan_dashboard(pool, today).await
}
