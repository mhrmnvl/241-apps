pub mod data;

use std::collections::HashMap;

use jiff::civil::Date;
use jiff_sqlx::ToSqlx;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use self::data::{CALENDAR_ENTRIES, CALENDAR_TYPE_NAMES, CalendarSeedEntry, HOLIDAY_TYPE_NAMES};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReferenceSeedReport {
    pub academic_year_id: Uuid,
    pub academic_year_name: String,
    pub calendar_types_created: usize,
    pub calendar_types_total: usize,
    pub calendars_created: usize,
    pub calendars_total: usize,
}

#[derive(sqlx::FromRow)]
struct ActiveYearRow {
    id: Uuid,
    name: String,
    start_year: i32,
}

#[derive(sqlx::FromRow)]
struct SemesterRow {
    id: Uuid,
    type_code: String,
}

fn resolve_date(year: i32, month: u32, day: u32) -> Result<Date, String> {
    let invalid = || format!("invalid date {year}-{month:02}-{day:02}");
    Date::new(
        i16::try_from(year).map_err(|_| invalid())?,
        i8::try_from(month).map_err(|_| invalid())?,
        i8::try_from(day).map_err(|_| invalid())?,
    )
    .map_err(|_| invalid())
}

fn resolve_entry_semester(
    entry: &CalendarSeedEntry,
    odd_id: Option<Uuid>,
    even_id: Option<Uuid>,
) -> Option<Uuid> {
    if !entry.needs_semester {
        None
    } else if entry.in_second_half {
        even_id
    } else {
        odd_id
    }
}

async fn seed_calendar_types(
    tx: &mut Transaction<'_, Postgres>,
) -> Result<(HashMap<&'static str, Uuid>, usize, usize), Box<dyn std::error::Error>> {
    let mut type_ids = HashMap::with_capacity(CALENDAR_TYPE_NAMES.len());
    let mut created = 0usize;
    for name in CALENDAR_TYPE_NAMES {
        let existing: Option<Uuid> = sqlx::query_scalar(
            "SELECT id FROM academic_calendar_types
             WHERE LOWER(name) = LOWER($1) AND deleted_at IS NULL
             LIMIT 1",
        )
        .bind(name)
        .fetch_optional(&mut **tx)
        .await?;
        let id = if let Some(found) = existing {
            found
        } else {
            created += 1;
            sqlx::query_scalar(
                "INSERT INTO academic_calendar_types (name, is_holiday) VALUES ($1, $2) RETURNING id",
            )
            .bind(name)
            .bind(HOLIDAY_TYPE_NAMES.contains(&name))
            .fetch_one(&mut **tx)
            .await?
        };
        type_ids.insert(name, id);
    }
    let total: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM academic_calendar_types WHERE deleted_at IS NULL")
            .fetch_one(&mut **tx)
            .await?;
    Ok((type_ids, created, usize::try_from(total)?))
}

async fn insert_calendar_if_missing(
    tx: &mut Transaction<'_, Postgres>,
    year: &ActiveYearRow,
    semester_id: Option<Uuid>,
    type_id: Uuid,
    entry: &CalendarSeedEntry,
) -> Result<bool, Box<dyn std::error::Error>> {
    let cal_year = year.start_year + i32::from(entry.in_second_half);
    let start_date = resolve_date(cal_year, entry.start_month, entry.start_day)?;
    let end_date = resolve_date(cal_year, entry.end_month, entry.end_day)?;
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(
            SELECT 1 FROM academic_calendars
            WHERE academic_year_id = $1 AND title = $2 AND deleted_at IS NULL
        )",
    )
    .bind(year.id)
    .bind(entry.title)
    .fetch_one(&mut **tx)
    .await?;
    if exists {
        return Ok(false);
    }
    sqlx::query(
        "INSERT INTO academic_calendars (
            academic_year_id, semester_id, title, type_id,
            start_date, end_date, description
         ) VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(year.id)
    .bind(semester_id)
    .bind(entry.title)
    .bind(type_id)
    .bind(start_date.to_sqlx())
    .bind(end_date.to_sqlx())
    .bind(entry.description)
    .execute(&mut **tx)
    .await?;
    Ok(true)
}

async fn seed_calendar_entries(
    tx: &mut Transaction<'_, Postgres>,
    year: &ActiveYearRow,
    odd_id: Option<Uuid>,
    even_id: Option<Uuid>,
    type_ids: &HashMap<&'static str, Uuid>,
) -> Result<(usize, usize), Box<dyn std::error::Error>> {
    let mut created = 0usize;
    for entry in &CALENDAR_ENTRIES {
        let &type_id = type_ids
            .get(entry.type_name)
            .ok_or_else(|| format!("calendar type not found: {}", entry.type_name))?;
        let semester_id = resolve_entry_semester(entry, odd_id, even_id);
        if insert_calendar_if_missing(tx, year, semester_id, type_id, entry).await? {
            created += 1;
        }
    }
    let total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM academic_calendars
         WHERE academic_year_id = $1 AND deleted_at IS NULL",
    )
    .bind(year.id)
    .fetch_one(&mut **tx)
    .await?;
    Ok((created, usize::try_from(total)?))
}

pub async fn run(pool: &PgPool) -> Result<ReferenceSeedReport, Box<dyn std::error::Error>> {
    let year: ActiveYearRow = sqlx::query_as(
        "SELECT id, name, start_year
         FROM academic_years
         WHERE is_active = true AND deleted_at IS NULL
         LIMIT 1",
    )
    .fetch_optional(pool)
    .await?
    .ok_or("no active academic year found")?;

    let mut tx = pool.begin().await?;
    let semesters: Vec<SemesterRow> = sqlx::query_as(
        "SELECT s.id, st.code AS type_code
         FROM semesters s
         JOIN semester_types st ON st.id = s.type_id
         WHERE s.academic_year_id = $1 AND s.deleted_at IS NULL AND st.deleted_at IS NULL",
    )
    .bind(year.id)
    .fetch_all(&mut *tx)
    .await?;

    let odd_id = semesters
        .iter()
        .find(|s| s.type_code == "ODD")
        .map(|s| s.id);
    let even_id = semesters
        .iter()
        .find(|s| s.type_code == "EVEN")
        .map(|s| s.id);

    let (type_ids, types_created, types_total) = seed_calendar_types(&mut tx).await?;
    let (cals_created, cals_total) =
        seed_calendar_entries(&mut tx, &year, odd_id, even_id, &type_ids).await?;
    tx.commit().await?;

    Ok(ReferenceSeedReport {
        academic_year_id: year.id,
        academic_year_name: year.name,
        calendar_types_created: types_created,
        calendar_types_total: types_total,
        calendars_created: cals_created,
        calendars_total: cals_total,
    })
}
