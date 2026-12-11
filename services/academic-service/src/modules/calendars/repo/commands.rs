use jiff_sqlx::ToSqlx;
use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::{CALENDAR_DETAIL_SELECT, CalendarDetailRow, hydrate_classrooms};
use crate::modules::calendars::dtos::{
    AcademicCalendarDto, ResolvedCalendarUpdate, ValidatedCreateAcademicCalendar,
};

async fn fetch_detail_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<AcademicCalendarDto, AppError> {
    let sql = format!("{CALENDAR_DETAIL_SELECT} WHERE ac.id = $1 AND ac.deleted_at IS NULL");
    let row: Option<CalendarDetailRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(&mut **tx)
        .await?;
    let row = row.ok_or_else(|| AppError::not_found("Entri kalender akademik tidak ditemukan"))?;
    let mut items = vec![AcademicCalendarDto::from(row)];
    hydrate_classrooms(&mut **tx, &mut items).await?;
    items
        .pop()
        .ok_or_else(|| AppError::not_found("Entri kalender akademik tidak ditemukan"))
}

async fn insert_classrooms_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    calendar_id: Uuid,
    classroom_ids: &[Uuid],
) -> Result<(), AppError> {
    if classroom_ids.is_empty() {
        return Ok(());
    }
    sqlx::query(
        "INSERT INTO academic_calendar_classrooms (academic_calendar_id, classroom_id)
         SELECT $1, UNNEST($2::uuid[])",
    )
    .bind(calendar_id)
    .bind(classroom_ids)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub(crate) async fn insert_tx(
    pool: &PgPool,
    input: &ValidatedCreateAcademicCalendar,
) -> Result<AcademicCalendarDto, AppError> {
    let mut tx = pool.begin().await?;
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO academic_calendars (
             academic_year_id, semester_id, title, type_id,
             start_date, end_date, start_time, end_time, description
         )
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
         RETURNING id",
    )
    .bind(input.academic_year_id)
    .bind(input.semester_id)
    .bind(&input.title)
    .bind(input.type_id)
    .bind(input.start_date.to_sqlx())
    .bind(input.end_date.to_sqlx())
    .bind(input.start_time.map(ToSqlx::to_sqlx))
    .bind(input.end_time.map(ToSqlx::to_sqlx))
    .bind(&input.description)
    .fetch_one(&mut *tx)
    .await?;

    insert_classrooms_in_tx(&mut tx, id, &input.classroom_ids).await?;
    let dto = fetch_detail_in_tx(&mut tx, id).await?;
    tx.commit().await?;
    Ok(dto)
}

pub(crate) async fn apply_update_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    update: &ResolvedCalendarUpdate,
) -> Result<AcademicCalendarDto, AppError> {
    let updated_id: Option<Uuid> = sqlx::query_scalar(
        "UPDATE academic_calendars
         SET academic_year_id = $2,
             semester_id = $3,
             title = COALESCE($4, title),
             type_id = $5,
             start_date = $6,
             end_date = $7,
             start_time = $8,
             end_time = $9,
             description = CASE WHEN $10 THEN $11 ELSE description END
         WHERE id = $1 AND deleted_at IS NULL
         RETURNING id",
    )
    .bind(id)
    .bind(update.academic_year_id)
    .bind(update.semester_id)
    .bind(&update.title)
    .bind(update.type_id)
    .bind(update.start_date.to_sqlx())
    .bind(update.end_date.to_sqlx())
    .bind(update.start_time.map(ToSqlx::to_sqlx))
    .bind(update.end_time.map(ToSqlx::to_sqlx))
    .bind(update.description.is_changed())
    .bind(update.description.value().map(String::as_str))
    .fetch_optional(&mut **tx)
    .await?;

    let updated_id =
        updated_id.ok_or_else(|| AppError::not_found("Entri kalender akademik tidak ditemukan"))?;

    if let Some(ref classroom_ids) = update.classroom_ids {
        sqlx::query("DELETE FROM academic_calendar_classrooms WHERE academic_calendar_id = $1")
            .bind(updated_id)
            .execute(&mut **tx)
            .await?;
        insert_classrooms_in_tx(tx, updated_id, classroom_ids).await?;
    }

    fetch_detail_in_tx(tx, updated_id).await
}

pub(crate) async fn soft_delete(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    let affected = sqlx::query(
        "UPDATE academic_calendars
         SET deleted_at = now()
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .execute(pool)
    .await?
    .rows_affected();
    if affected == 0 {
        return Err(AppError::not_found(
            "Entri kalender akademik tidak ditemukan",
        ));
    }
    Ok(())
}

pub(crate) async fn bulk_soft_delete_tx(
    pool: &PgPool,
    unique_ids: &[Uuid],
) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    let affected = sqlx::query(
        "UPDATE academic_calendars
         SET deleted_at = now()
         WHERE id = ANY($1) AND deleted_at IS NULL",
    )
    .bind(unique_ids)
    .execute(&mut *tx)
    .await?
    .rows_affected();

    let expected = u64::try_from(unique_ids.len()).unwrap_or(u64::MAX);
    if affected != expected {
        tx.rollback().await?;
        let missing = expected.saturating_sub(affected);
        return Err(AppError::not_found(format!(
            "{missing} dari {expected} entri kalender akademik tidak ditemukan"
        )));
    }
    tx.commit().await?;
    Ok(())
}
