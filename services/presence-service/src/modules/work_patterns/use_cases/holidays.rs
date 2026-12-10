use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use super::super::domain::{
    MAX_BULK_HOLIDAYS, MAX_HOLIDAY_NAME_LEN, MIN_HOLIDAY_UPDATE_NAME_LEN, ValidatedHolidayInput,
    deduplicate_holiday_inputs, validate_trimmed_len,
};
use super::super::http::dto::{
    BulkNonWorkingDaysInput, ListNonWorkingDaysQuery, NonWorkingDayDto, NonWorkingDayImportDto,
    UpdateNonWorkingDayInput,
};
use super::super::repo;
use crate::shared::date::parse_flexible_date;

pub(crate) async fn list(
    pool: &PgPool,
    query: ListNonWorkingDaysQuery,
) -> Result<Vec<NonWorkingDayDto>, AppError> {
    let from = query.from.as_deref().map(parse_flexible_date).transpose()?;
    let to = query.to.as_deref().map(parse_flexible_date).transpose()?;
    repo::holidays::list_holidays(pool, from, to).await
}

pub(crate) async fn bulk_import(
    pool: &PgPool,
    input: BulkNonWorkingDaysInput,
) -> Result<NonWorkingDayImportDto, AppError> {
    let total = input.days.len();
    if total > MAX_BULK_HOLIDAYS {
        return Err(AppError::bad_request_code(
            "TOO_MANY_ITEMS",
            format!("Maksimal {MAX_BULK_HOLIDAYS} hari libur per permintaan"),
        ));
    }
    let mut validated = Vec::with_capacity(total);
    for item in input.days {
        let date = parse_flexible_date(&item.date)?;
        let name = validate_trimmed_len(
            &item.name,
            1,
            MAX_HOLIDAY_NAME_LEN,
            "INVALID_HOLIDAY_NAME",
            "Nama hari libur",
        )?;
        validated.push(ValidatedHolidayInput {
            date,
            name,
            source_calendar_id: item.source_calendar_id,
        });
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
        "INVALID_HOLIDAY_NAME",
        "Nama hari libur",
    )?;
    repo::holidays::update_holiday(pool, id, &name).await
}

pub(crate) async fn soft_delete(pool: &PgPool, id: Uuid) -> Result<NonWorkingDayDto, AppError> {
    repo::holidays::soft_delete_holiday(pool, id).await
}
