use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use super::super::domain::{
    MAX_PATTERN_NAME_LEN, MIN_PATTERN_NAME_LEN, ValidatedDayInput, validate_grace_minutes,
    validate_pattern_days, validate_trimmed_len,
};
use super::super::http::dto::{
    CreateWorkPatternInput, ReplaceWorkPatternDaysInput, UpdateWorkPatternInput, WorkPatternDayDto,
    WorkPatternDto, WorkPatternWithDaysDto,
};
use super::super::repo;

pub(crate) async fn list(pool: &PgPool) -> Result<Vec<WorkPatternWithDaysDto>, AppError> {
    repo::patterns::list_with_days(pool).await
}

pub(crate) async fn create(
    pool: &PgPool,
    input: CreateWorkPatternInput,
) -> Result<WorkPatternDto, AppError> {
    let name = validate_trimmed_len(
        &input.name,
        MIN_PATTERN_NAME_LEN,
        MAX_PATTERN_NAME_LEN,
        "INVALID_PATTERN_NAME",
        "Nama pola kerja",
    )?;
    let grace_minutes = validate_grace_minutes(input.grace_minutes)?;
    let is_default = input.is_default.unwrap_or(false);
    repo::patterns::insert_pattern(pool, &name, grace_minutes, is_default).await
}

pub(crate) async fn update(
    pool: &PgPool,
    id: Uuid,
    input: UpdateWorkPatternInput,
) -> Result<WorkPatternDto, AppError> {
    let name = input
        .name
        .as_deref()
        .map(|raw| {
            validate_trimmed_len(
                raw,
                MIN_PATTERN_NAME_LEN,
                MAX_PATTERN_NAME_LEN,
                "INVALID_PATTERN_NAME",
                "Nama pola kerja",
            )
        })
        .transpose()?;
    let grace_minutes = input
        .grace_minutes
        .map(validate_grace_minutes)
        .transpose()?;
    repo::patterns::update_pattern(pool, id, name.as_deref(), grace_minutes, input.is_default).await
}

pub(crate) async fn soft_delete(pool: &PgPool, id: Uuid) -> Result<WorkPatternDto, AppError> {
    repo::patterns::soft_delete_pattern(pool, id).await
}

pub(crate) async fn replace_days(
    pool: &PgPool,
    id: Uuid,
    input: ReplaceWorkPatternDaysInput,
) -> Result<Vec<WorkPatternDayDto>, AppError> {
    let raw: Vec<ValidatedDayInput> = input
        .days
        .into_iter()
        .map(|day| ValidatedDayInput {
            weekday: day.weekday,
            is_working_day: day.is_working_day,
            start_time: day.start_time,
            end_time: day.end_time,
        })
        .collect();
    let validated = validate_pattern_days(raw)?;
    repo::patterns::replace_days(pool, id, &validated).await
}
