use std::collections::{BTreeMap, HashSet};

use jiff::civil::Date;
use platform_core::error::AppError;
use platform_core::time::check_date_range;
use sqlx::PgPool;
use uuid::Uuid;

use super::super::domain::{
    MAX_BULK_HOLIDAYS, MAX_HOLIDAY_NAME_LEN, MIN_HOLIDAY_UPDATE_NAME_LEN, ValidatedHolidayInput,
    deduplicate_holiday_inputs, validate_trimmed_len,
};
use super::super::http::dto::{
    BulkNonWorkingDaysInput, HolidayDto, ListNonWorkingDaysQuery, NonWorkingDayDto,
    NonWorkingDayImportDto, UpdateNonWorkingDayInput,
};
use super::super::repo;
use crate::platform::school_calendar::SchoolHoliday;
use crate::shared::date::require_date;
use crate::state::PresenceState;

const MAX_LISTED_DAYS: i64 = 366;

pub(crate) async fn list(
    state: &PresenceState,
    query: ListNonWorkingDaysQuery,
) -> Result<Vec<HolidayDto>, AppError> {
    check_date_range(query.date_from, query.date_to, MAX_LISTED_DAYS)?;
    let calendar = state
        .school_calendar
        .holidays(query.date_from, query.date_to)
        .await?;
    list_with_calendar(&state.pool, &calendar, query.date_from, query.date_to).await
}

pub(super) async fn dates_in_months(
    state: &PresenceState,
    start: Date,
    end: Date,
) -> Result<HashSet<Date>, AppError> {
    let (first, last) = (start.first_of_month(), end.last_of_month());
    let calendar = state.school_calendar.holidays(first, last).await?;
    let days = list_with_calendar(&state.pool, &calendar, first, last).await?;
    Ok(days.into_iter().map(|day| day.date).collect())
}

pub(super) async fn is_non_working_day(
    state: &PresenceState,
    date: Date,
) -> Result<bool, AppError> {
    let (first, last) = (date.first_of_month(), date.last_of_month());
    let calendar = state.school_calendar.holidays(first, last).await;
    let calendar = calendar.unwrap_or_else(|error| {
        tracing::warn!(%date, %error, "day judged without the academic calendar");
        Vec::new()
    });
    let days = list_with_calendar(&state.pool, &calendar, first, last).await?;
    Ok(days.iter().any(|day| day.date == date))
}

async fn list_with_calendar(
    pool: &PgPool,
    calendar: &[SchoolHoliday],
    from: Date,
    to: Date,
) -> Result<Vec<HolidayDto>, AppError> {
    let mut days = BTreeMap::new();
    for entry in calendar {
        let mut cursor = Some(entry.start_date.max(from));
        while let Some(date) = cursor.filter(|date| *date <= entry.end_date.min(to)) {
            days.entry(date).or_insert_with(|| HolidayDto {
                id: None,
                date,
                name: entry.title.clone(),
                source_calendar_id: Some(entry.id),
            });
            cursor = date.tomorrow().ok();
        }
    }
    let live: HashSet<Uuid> = calendar.iter().map(|entry| entry.id).collect();
    for day in repo::holidays::list_staff_holidays(pool, from, to).await? {
        if day.source_calendar_id.is_none_or(|id| !live.contains(&id)) {
            days.entry(day.date).or_insert(day);
        }
    }
    Ok(days.into_values().collect())
}

pub(crate) async fn bulk_import(
    pool: &PgPool,
    input: BulkNonWorkingDaysInput,
) -> Result<NonWorkingDayImportDto, AppError> {
    let total = input.days.len();
    if total > MAX_BULK_HOLIDAYS {
        return Err(AppError::bad_request("TOO_MANY_HOLIDAYS").with("max", MAX_BULK_HOLIDAYS));
    }
    let mut validated = Vec::with_capacity(total);
    for item in input.days {
        let date = require_date(&item.date)?;
        let name = validate_trimmed_len(&item.name, 1, MAX_HOLIDAY_NAME_LEN, "holidayName")?;
        validated.push(ValidatedHolidayInput { date, name });
    }
    let deduped = deduplicate_holiday_inputs(validated);
    let imported = repo::holidays::bulk_insert_holidays(pool, &deduped).await?;
    let total_i32 =
        i32::try_from(total).map_err(|_| AppError::internal("Holiday batch size overflow"))?;
    let skipped = (total_i32 - imported).max(0);
    Ok(NonWorkingDayImportDto { imported, skipped })
}

pub(crate) async fn update(
    pool: &PgPool,
    id: Uuid,
    input: UpdateNonWorkingDayInput,
) -> Result<NonWorkingDayDto, AppError> {
    let name = validate_trimmed_len(
        &input.name,
        MIN_HOLIDAY_UPDATE_NAME_LEN,
        MAX_HOLIDAY_NAME_LEN,
        "holidayName",
    )?;
    repo::holidays::update_holiday(pool, id, &name).await
}

pub(crate) async fn soft_delete(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    repo::holidays::soft_delete_holiday(pool, id).await
}
