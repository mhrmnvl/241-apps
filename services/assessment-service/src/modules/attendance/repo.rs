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

pub(super) fn patch_str_parts(field: PatchField<String>) -> (i16, Option<String>) {
    match field {
        PatchField::Unchanged => (0, None),
        PatchField::Set(val) => (1, Some(val)),
        PatchField::Clear => (2, None),
    }
}
