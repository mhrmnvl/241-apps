use jiff::civil::{Time, time};
use serde::{Deserialize, Serialize};
use service_kit::error::AppError;
use utoipa::ToSchema;

use super::editorial::{check_count, trim_bounds};

const MAX_DAY_ACTIVITIES: usize = 12;
const DAY_START: Time = time(5, 0, 0, 0);
const DAY_END: Time = time(21, 0, 0, 0);
const TIME_FORMAT: &str = "%H:%M";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SchoolProfileDayActivityDto {
    #[schema(example = "07:00")]
    pub start_time: String,
    pub title: String,
    pub text: String,
}

pub(super) fn validate_day_activities(
    input: Vec<SchoolProfileDayActivityDto>,
) -> Result<Vec<SchoolProfileDayActivityDto>, AppError> {
    check_count(input.len(), MAX_DAY_ACTIVITIES, "dayActivities")?;
    let mut activities = input
        .into_iter()
        .map(|item| {
            Ok(SchoolProfileDayActivityDto {
                start_time: validate_start_time(&item.start_time)?,
                title: trim_bounds(&item.title, 1, 40, "activityTitle")?,
                text: trim_bounds(&item.text, 1, 200, "activityText")?,
            })
        })
        .collect::<Result<Vec<_>, AppError>>()?;
    activities.sort_by(|left, right| left.start_time.cmp(&right.start_time));
    if let Some([same, _]) = activities
        .array_windows()
        .find(|[left, right]| left.start_time == right.start_time)
    {
        return Err(AppError::bad_request("DUPLICATE_DAY_TIME").with("time", &same.start_time));
    }
    Ok(activities)
}

pub(super) fn parse_time(raw: &str) -> Result<Time, AppError> {
    Time::strptime(TIME_FORMAT, raw.trim()).map_err(|_| AppError::bad_request("INVALID_TIME"))
}

pub(super) fn format_time(time: Time) -> String {
    time.strftime(TIME_FORMAT).to_string()
}

fn validate_start_time(raw: &str) -> Result<String, AppError> {
    let start = parse_time(raw)?;
    if !(DAY_START..=DAY_END).contains(&start) {
        return Err(AppError::bad_request("DAY_TIME_OUT_OF_RANGE")
            .with("min", format_time(DAY_START))
            .with("max", format_time(DAY_END)));
    }
    Ok(format_time(start))
}
