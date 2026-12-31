use serde::{Deserialize, Serialize};
use service_kit::error::AppError;
use utoipa::ToSchema;

use super::day_activities::{format_time, parse_time};
use super::editorial::{check_count, check_range, refuse_repeats, trim_bounds};

const MAX_VISIT_TIMES: usize = 6;
const MAX_VISIT_PEOPLE: i32 = 200;
const VIDEO_ID_LENGTH: usize = 11;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SchoolProfileVisitDto {
    #[schema(example = json!([1, 3]))]
    pub days: Vec<i32>,
    #[schema(example = json!(["08:00", "13:00"]))]
    pub times: Vec<String>,
    #[schema(minimum = 1, maximum = 200)]
    pub max_people: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SchoolProfileVideoDto {
    #[schema(example = "dQw4w9WgXcQ")]
    pub video_id: String,
    pub title: String,
}

pub(super) fn validate_visit(
    input: Option<SchoolProfileVisitDto>,
) -> Result<Option<SchoolProfileVisitDto>, AppError> {
    let Some(visit) = input else {
        return Ok(None);
    };
    check_count(visit.times.len(), MAX_VISIT_TIMES, "visitTimes")?;
    for (is_empty, field) in [
        (visit.days.is_empty(), "visitDays"),
        (visit.times.is_empty(), "visitTimes"),
    ] {
        if is_empty {
            return Err(AppError::bad_request("FIELD_REQUIRED").with("field", field));
        }
    }
    let mut days = visit
        .days
        .into_iter()
        .map(|day| check_range(day, 1, 7, "visitDays"))
        .collect::<Result<Vec<_>, _>>()?;
    let mut times = visit
        .times
        .iter()
        .map(|time| parse_time(time).map(format_time))
        .collect::<Result<Vec<_>, _>>()?;
    refuse_repeats(&days, "visitDays")?;
    refuse_repeats(&times, "visitTimes")?;
    days.sort_unstable();
    times.sort_unstable();
    Ok(Some(SchoolProfileVisitDto {
        days,
        times,
        max_people: check_range(visit.max_people, 1, MAX_VISIT_PEOPLE, "visitPeople")?,
    }))
}

pub(super) fn validate_video(
    input: Option<SchoolProfileVideoDto>,
) -> Result<Option<SchoolProfileVideoDto>, AppError> {
    let Some(video) = input else {
        return Ok(None);
    };
    let is_id = video.video_id.len() == VIDEO_ID_LENGTH
        && video
            .video_id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'));
    if !is_id {
        return Err(AppError::bad_request("INVALID_VIDEO"));
    }
    Ok(Some(SchoolProfileVideoDto {
        title: trim_bounds(&video.title, 1, 100, "videoTitle")?,
        video_id: video.video_id,
    }))
}
