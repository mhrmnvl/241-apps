pub(super) mod assignments;
pub(super) mod holidays;
pub(super) mod patterns;

use std::collections::{HashMap, HashSet};

use jiff::civil::Date;
use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::domain::ResolvedPattern;
use super::http::dto::{WorkPatternDayDto, WorkPatternDto, WorkPatternWithDaysDto};
use crate::shared::date::weekday_sunday_zero;

#[derive(FromRow)]
pub(super) struct WorkPatternRow {
    pub id: Uuid,
    pub name: String,
    pub is_default: bool,
    pub grace_minutes: i32,
    pub created_at: jiff_sqlx::Timestamp,
    pub updated_at: jiff_sqlx::Timestamp,
}

impl WorkPatternRow {
    pub(super) fn into_with_days(self, days: Vec<WorkPatternDayDto>) -> WorkPatternWithDaysDto {
        WorkPatternWithDaysDto {
            id: self.id,
            name: self.name,
            is_default: self.is_default,
            grace_minutes: self.grace_minutes,
            created_at: self.created_at.to_jiff(),
            updated_at: self.updated_at.to_jiff(),
            days,
        }
    }
}

impl From<WorkPatternRow> for WorkPatternDto {
    fn from(row: WorkPatternRow) -> Self {
        Self {
            id: row.id,
            name: row.name,
            is_default: row.is_default,
            grace_minutes: row.grace_minutes,
            created_at: row.created_at.to_jiff(),
            updated_at: row.updated_at.to_jiff(),
        }
    }
}

#[derive(FromRow)]
pub(super) struct WorkPatternDayRow {
    pub id: Uuid,
    pub work_pattern_id: Uuid,
    pub weekday: i32,
    pub is_working_day: bool,
    pub start_time: String,
    pub end_time: String,
}

impl From<WorkPatternDayRow> for WorkPatternDayDto {
    fn from(row: WorkPatternDayRow) -> Self {
        Self {
            id: row.id,
            work_pattern_id: row.work_pattern_id,
            weekday: row.weekday,
            is_working_day: row.is_working_day,
            start_time: row.start_time,
            end_time: row.end_time,
        }
    }
}

#[derive(FromRow)]
struct PatternMetaRow {
    id: Uuid,
    name: String,
    grace_minutes: i32,
}

#[derive(FromRow)]
struct DayScheduleRow {
    is_working_day: bool,
    start_time: String,
    end_time: String,
}

#[derive(FromRow)]
struct ExpansionPatternDayRow {
    id: Uuid,
    is_default: bool,
    weekday: Option<i32>,
    is_working_day: Option<bool>,
}

async fn load_pattern_meta(
    pool: &PgPool,
    user_id: Uuid,
    date: Date,
) -> Result<Option<PatternMetaRow>, AppError> {
    let assigned_id: Option<Uuid> = sqlx::query_scalar(
        "SELECT work_pattern_id FROM work_pattern_assignments \
         WHERE user_id = $1 AND deleted_at IS NULL \
           AND effective_from <= $2 AND (effective_to IS NULL OR effective_to >= $2) \
         ORDER BY effective_from DESC, id ASC LIMIT 1",
    )
    .bind(user_id)
    .bind(jiff_sqlx::Date::from(date))
    .fetch_optional(pool)
    .await?;

    let pattern = if let Some(pid) = assigned_id {
        sqlx::query_as(
            "SELECT id, name, grace_minutes FROM work_patterns WHERE id = $1 AND deleted_at IS NULL",
        )
        .bind(pid)
        .fetch_optional(pool)
        .await?
    } else {
        sqlx::query_as(
            "SELECT id, name, grace_minutes FROM work_patterns \
             WHERE is_default = true AND deleted_at IS NULL LIMIT 1",
        )
        .fetch_optional(pool)
        .await?
    };
    Ok(pattern)
}

pub(super) async fn resolve_pattern_for_user_and_date(
    pool: &PgPool,
    user_id: Uuid,
    date: Date,
) -> Result<ResolvedPattern, AppError> {
    let Some(pat) = load_pattern_meta(pool, user_id, date).await? else {
        return Ok(ResolvedPattern::no_pattern());
    };
    let day: Option<DayScheduleRow> = sqlx::query_as(
        "SELECT is_working_day, start_time, end_time FROM work_pattern_days \
         WHERE work_pattern_id = $1 AND weekday = $2",
    )
    .bind(pat.id)
    .bind(weekday_sunday_zero(date))
    .fetch_optional(pool)
    .await?;

    Ok(ResolvedPattern {
        work_pattern_id: Some(pat.id),
        pattern_name: Some(pat.name),
        grace_minutes: pat.grace_minutes,
        is_working_day: day.as_ref().is_none_or(|d| d.is_working_day),
        start_time: day.as_ref().map(|d| d.start_time.clone()),
        end_time: day.map(|d| d.end_time),
    })
}

pub(super) async fn load_expansion_patterns_and_days(
    pool: &PgPool,
    pattern_ids: &[Uuid],
) -> Result<(HashMap<Uuid, [bool; 7]>, Option<[bool; 7]>), AppError> {
    let rows: Vec<ExpansionPatternDayRow> = sqlx::query_as(
        "SELECT wp.id, wp.is_default, wpd.weekday, wpd.is_working_day \
         FROM work_patterns wp \
         LEFT JOIN work_pattern_days wpd ON wpd.work_pattern_id = wp.id \
         WHERE wp.deleted_at IS NULL AND (wp.id = ANY($1) OR wp.is_default = true)",
    )
    .bind(pattern_ids)
    .fetch_all(pool)
    .await?;

    let mut by_pattern: HashMap<Uuid, [bool; 7]> = HashMap::new();
    let mut default_id: Option<Uuid> = None;
    for row in rows {
        let entry = by_pattern.entry(row.id).or_insert([true; 7]);
        if row.is_default {
            default_id = Some(row.id);
        }
        if let (Some(wd), Some(is_working)) = (row.weekday, row.is_working_day)
            && let Some(slot) = usize::try_from(wd).ok().and_then(|idx| entry.get_mut(idx))
        {
            *slot = is_working;
        }
    }
    let default_days = default_id.and_then(|id| by_pattern.get(&id).copied());
    Ok((by_pattern, default_days))
}

pub(super) async fn load_default_working_weekdays(
    pool: &PgPool,
) -> Result<Option<HashSet<i32>>, AppError> {
    let default_id: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM work_patterns WHERE is_default = true AND deleted_at IS NULL LIMIT 1",
    )
    .fetch_optional(pool)
    .await?;
    let Some(pid) = default_id else {
        return Ok(None);
    };
    let weekdays: Vec<i32> = sqlx::query_scalar(
        "SELECT weekday FROM work_pattern_days WHERE work_pattern_id = $1 AND is_working_day = true",
    )
    .bind(pid)
    .fetch_all(pool)
    .await?;
    Ok(Some(weekdays.into_iter().collect()))
}
