use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use sqlx::{Executor, PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::calendars::domain::{
    CreateAcademicCalendarInput, UpdateAcademicCalendarInput, merge_patch_opt, validate_date_range,
    validate_time_pair,
};
use crate::modules::calendars::dtos::{
    AcademicCalendarDto, CalendarListFilter, CalendarState, PagedAcademicCalendars,
    ResolvedCalendarUpdate, ValidatedUpdateAcademicCalendar,
};
use crate::modules::calendars::repo::{commands, queries};

async fn validate_semester_year<'e, E>(
    exec: E,
    semester_id: Uuid,
    academic_year_id: Uuid,
) -> Result<(), AppError>
where
    E: Executor<'e, Database = Postgres>,
{
    let sem_year_id = queries::find_semester_academic_year_id(exec, semester_id)
        .await?
        .ok_or_else(|| AppError::not_found("Semester tidak ditemukan"))?;
    if sem_year_id != academic_year_id {
        return Err(AppError::bad_request(
            "Semester tidak termasuk dalam tahun ajaran yang dipilih",
        ));
    }
    Ok(())
}

async fn validate_classrooms_exist<'e, E>(exec: E, classroom_ids: &[Uuid]) -> Result<(), AppError>
where
    E: Executor<'e, Database = Postgres>,
{
    if classroom_ids.is_empty() {
        return Ok(());
    }
    let expected = i64::try_from(classroom_ids.len())
        .map_err(|_| AppError::bad_request("Daftar kelas terlalu banyak"))?;
    let found = queries::count_existing_classrooms(exec, classroom_ids).await?;
    if found != expected {
        return Err(AppError::not_found("Kelas tidak ditemukan"));
    }
    Ok(())
}

fn resolve_update(
    current: CalendarState,
    validated: ValidatedUpdateAcademicCalendar,
) -> Result<ResolvedCalendarUpdate, AppError> {
    let start_date = validated.start_date.unwrap_or(current.start_date);
    let end_date = validated.end_date.unwrap_or(current.end_date);
    validate_date_range(start_date, end_date)?;
    let start_time = merge_patch_opt(current.start_time, &validated.start_time);
    let end_time = merge_patch_opt(current.end_time, &validated.end_time);
    validate_time_pair(start_time, end_time)?;
    Ok(ResolvedCalendarUpdate {
        academic_year_id: validated
            .academic_year_id
            .unwrap_or(current.academic_year_id),
        semester_id: merge_patch_opt(current.semester_id, &validated.semester_id),
        title: validated.title,
        type_id: validated.type_id.unwrap_or(current.type_id),
        start_date,
        end_date,
        start_time,
        end_time,
        description: validated.description,
        classroom_ids: validated.classroom_ids,
    })
}

async fn validate_update_references(
    tx: &mut Transaction<'_, Postgres>,
    current: CalendarState,
    semester_changed: bool,
    resolved: &ResolvedCalendarUpdate,
) -> Result<(), AppError> {
    let year_changed = resolved.academic_year_id != current.academic_year_id;
    if year_changed && !queries::academic_year_exists(&mut **tx, resolved.academic_year_id).await? {
        return Err(AppError::not_found("Tahun ajaran tidak ditemukan"));
    }
    if resolved.type_id != current.type_id
        && !queries::calendar_type_exists(&mut **tx, resolved.type_id).await?
    {
        return Err(AppError::not_found(
            "Tipe kalender akademik tidak ditemukan",
        ));
    }
    if (semester_changed || year_changed)
        && let Some(semester_id) = resolved.semester_id
    {
        validate_semester_year(&mut **tx, semester_id, resolved.academic_year_id).await?;
    }
    if let Some(ref classroom_ids) = resolved.classroom_ids {
        validate_classrooms_exist(&mut **tx, classroom_ids).await?;
    }
    Ok(())
}

pub(crate) async fn list_paged(
    pool: &PgPool,
    filter: &CalendarListFilter,
    page: NormalizedPagination,
) -> Result<PagedAcademicCalendars, AppError> {
    let (items, total) = queries::list_paged(pool, filter, page).await?;
    Ok(PagedAcademicCalendars { items, total })
}

pub(crate) async fn get_by_id(pool: &PgPool, id: Uuid) -> Result<AcademicCalendarDto, AppError> {
    queries::find_by_id(pool, id).await
}

pub(crate) async fn create(
    pool: &PgPool,
    input: CreateAcademicCalendarInput,
) -> Result<AcademicCalendarDto, AppError> {
    let validated = input.validate()?;
    if !queries::academic_year_exists(pool, validated.academic_year_id).await? {
        return Err(AppError::not_found("Tahun ajaran tidak ditemukan"));
    }
    if !queries::calendar_type_exists(pool, validated.type_id).await? {
        return Err(AppError::not_found(
            "Tipe kalender akademik tidak ditemukan",
        ));
    }
    if let Some(semester_id) = validated.semester_id {
        validate_semester_year(pool, semester_id, validated.academic_year_id).await?;
    }
    validate_classrooms_exist(pool, &validated.classroom_ids).await?;
    commands::insert_tx(pool, &validated).await
}

pub(crate) async fn update(
    pool: &PgPool,
    id: Uuid,
    input: UpdateAcademicCalendarInput,
) -> Result<AcademicCalendarDto, AppError> {
    let validated = input.validate()?;
    let semester_changed = validated.semester_id.is_changed();
    let mut tx = pool.begin().await?;
    let current = queries::lock_state_in_tx(&mut tx, id).await?;
    let resolved = resolve_update(current, validated)?;
    validate_update_references(&mut tx, current, semester_changed, &resolved).await?;
    let dto = commands::apply_update_in_tx(&mut tx, id, &resolved).await?;
    tx.commit().await?;
    Ok(dto)
}

pub(crate) async fn delete(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    commands::soft_delete(pool, id).await
}
