use chrono::Datelike;
use platform_core::error::AppError;
use platform_core::time::jakarta_date;
use uuid::Uuid;

use super::super::http::dto::{DailyPresenceDto, MyDailyPresenceDto};
use super::super::repo;
use crate::state::PresenceState;

pub(crate) async fn execute(
    state: &PresenceState,
    user_id: Uuid,
    year_opt: Option<i32>,
    month_opt: Option<i32>,
) -> Result<MyDailyPresenceDto, AppError> {
    let today = jakarta_date(state.clock.now(), state.tz);
    let year = year_opt.unwrap_or_else(|| today.year());
    let month = month_opt.unwrap_or_else(|| i32::try_from(today.month()).unwrap_or(1));
    let (first, last, _) = super::parse_period_bounds(year, month)?;
    let rows = repo::queries::list_for_user_in_range(&state.pool, user_id, first, last).await?;
    let days = rows.into_iter().map(DailyPresenceDto::from).collect();
    Ok(MyDailyPresenceDto { year, month, days })
}
