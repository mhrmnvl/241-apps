use jiff::civil::Date;
use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use platform_core::patch::PatchField;
use sqlx::{PgPool, Postgres, QueryBuilder};
use uuid::Uuid;

use crate::shared::types::AttendanceStatus;

#[derive(Debug, Clone, sqlx::FromRow)]
pub(crate) struct AttendanceRow {
    pub id: Uuid,
    pub enrollment_id: Uuid,
    pub schedule_id: Option<Uuid>,
    pub date: jiff_sqlx::Date,
    pub status: String,
    pub note: Option<String>,
}

pub(crate) enum ExistingAttendanceState {
    Missing,
    Active,
    SoftDeleted(Uuid),
}

pub(crate) struct AttendanceListSqlFilter<'a> {
    pub enrollment_ids: Option<&'a [Uuid]>,
    pub schedule_id: Option<Uuid>,
    pub status: Option<AttendanceStatus>,
    pub date: Option<Date>,
}

const ATTENDANCE_COLS: &str = "id, enrollment_id, schedule_id, date, status, note";

fn push_filters(qb: &mut QueryBuilder<Postgres>, filter: &AttendanceListSqlFilter<'_>) {
    qb.push(" WHERE deleted_at IS NULL");
    if let Some(status) = filter.status {
        qb.push(" AND status = ").push_bind(status.as_str());
    }
    if let Some(date) = filter.date {
        qb.push(" AND date = ")
            .push_bind(jiff_sqlx::Date::from(date));
    }
    if let Some(schedule_id) = filter.schedule_id {
        qb.push(" AND schedule_id = ").push_bind(schedule_id);
    }
    if let Some(ids) = filter.enrollment_ids {
        qb.push(" AND enrollment_id = ANY(")
            .push_bind(ids)
            .push(")");
    }
}

pub(crate) async fn find_page(
    pool: &PgPool,
    filter: &AttendanceListSqlFilter<'_>,
    page: NormalizedPagination,
) -> Result<(Vec<AttendanceRow>, i64), AppError> {
    if matches!(filter.enrollment_ids, Some([])) {
        return Ok((Vec::new(), 0));
    }
    let mut count_qb = QueryBuilder::<Postgres>::new("SELECT COUNT(*) FROM attendances");
    push_filters(&mut count_qb, filter);
    let total: i64 = count_qb.build_query_scalar().fetch_one(pool).await?;

    let mut list_qb =
        QueryBuilder::<Postgres>::new(format!("SELECT {ATTENDANCE_COLS} FROM attendances"));
    push_filters(&mut list_qb, filter);
    list_qb
        .push(" ORDER BY date DESC, id ASC LIMIT ")
        .push_bind(page.limit)
        .push(" OFFSET ")
        .push_bind(page.offset);
    let rows = list_qb
        .build_query_as::<AttendanceRow>()
        .fetch_all(pool)
        .await?;
    Ok((rows, total))
}

pub(crate) async fn find_by_id(pool: &PgPool, id: Uuid) -> Result<Option<AttendanceRow>, AppError> {
    let sql =
        format!("SELECT {ATTENDANCE_COLS} FROM attendances WHERE id = $1 AND deleted_at IS NULL");
    Ok(sqlx::query_as::<_, AttendanceRow>(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await?)
}

pub(crate) async fn find_existing_key(
    pool: &PgPool,
    enrollment_id: Uuid,
    date: Date,
    schedule_id: Option<Uuid>,
) -> Result<ExistingAttendanceState, AppError> {
    let row: Option<(Uuid, Option<jiff_sqlx::Timestamp>)> = sqlx::query_as(
        "SELECT id, deleted_at FROM attendances \
         WHERE enrollment_id = $1 AND date = $2 AND schedule_id IS NOT DISTINCT FROM $3",
    )
    .bind(enrollment_id)
    .bind(jiff_sqlx::Date::from(date))
    .bind(schedule_id)
    .fetch_optional(pool)
    .await?;
    Ok(match row {
        None => ExistingAttendanceState::Missing,
        Some((_, None)) => ExistingAttendanceState::Active,
        Some((id, Some(_))) => ExistingAttendanceState::SoftDeleted(id),
    })
}

pub(crate) async fn insert(
    pool: &PgPool,
    enrollment_id: Uuid,
    schedule_id: Option<Uuid>,
    date: Date,
    status: AttendanceStatus,
    note: Option<&str>,
) -> Result<AttendanceRow, AppError> {
    let sql = format!(
        "INSERT INTO attendances (enrollment_id, schedule_id, date, status, note) \
         VALUES ($1, $2, $3, $4, $5) RETURNING {ATTENDANCE_COLS}"
    );
    Ok(sqlx::query_as::<_, AttendanceRow>(sqlx::AssertSqlSafe(sql))
        .bind(enrollment_id)
        .bind(schedule_id)
        .bind(jiff_sqlx::Date::from(date))
        .bind(status.as_str())
        .bind(note)
        .fetch_one(pool)
        .await?)
}

pub(crate) async fn restore(
    pool: &PgPool,
    id: Uuid,
    status: AttendanceStatus,
    note: Option<&str>,
) -> Result<AttendanceRow, AppError> {
    let sql = format!(
        "UPDATE attendances SET status = $2, note = $3, deleted_at = NULL \
         WHERE id = $1 RETURNING {ATTENDANCE_COLS}"
    );
    Ok(sqlx::query_as::<_, AttendanceRow>(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(status.as_str())
        .bind(note)
        .fetch_one(pool)
        .await?)
}

pub(crate) async fn update(
    pool: &PgPool,
    id: Uuid,
    status: Option<AttendanceStatus>,
    note: PatchField<String>,
) -> Result<Option<AttendanceRow>, AppError> {
    let (note_mode, note_val) = patch_str_parts(note);
    let sql = format!(
        "UPDATE attendances SET \
         status = COALESCE($2, status), \
         note = CASE WHEN $3 = 1 THEN $4 WHEN $3 = 2 THEN NULL ELSE note END \
         WHERE id = $1 AND deleted_at IS NULL \
         RETURNING {ATTENDANCE_COLS}"
    );
    Ok(sqlx::query_as::<_, AttendanceRow>(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(status.map(AttendanceStatus::as_str))
        .bind(note_mode)
        .bind(note_val)
        .fetch_optional(pool)
        .await?)
}

pub(crate) async fn soft_delete(pool: &PgPool, id: Uuid) -> Result<bool, AppError> {
    let res = sqlx::query(
        "UPDATE attendances SET deleted_at = NOW() WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .execute(pool)
    .await?;
    Ok(res.rows_affected() > 0)
}

pub(super) fn patch_str_parts(field: PatchField<String>) -> (i16, Option<String>) {
    match field {
        PatchField::Unchanged => (0, None),
        PatchField::Set(val) => (1, Some(val)),
        PatchField::Clear => (2, None),
    }
}
