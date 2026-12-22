use platform_core::ids::dedup_uuids;
use std::collections::HashMap;
use std::str::FromStr;

use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_activities::domain::{
    ActivityEventRef, ActivityScheduleSummary, ExamActivity, ExamEventStatus, types_in_category,
};
use crate::modules::exam_packages::ExamPackageStatus;
use crate::shared::policy::{ExamCategory, ExamType};

use super::{ACTIVITY_COLS, ActivityRow};

#[derive(FromRow)]
struct EventRefRow {
    semester_id: Uuid,
    #[sqlx(rename = "type")]
    exam_type: String,
    status: String,
    starts_at: jiff_sqlx::Timestamp,
    ends_at: jiff_sqlx::Timestamp,
}

#[derive(FromRow)]
struct ScheduleSummaryRow {
    id: Uuid,
    classroom_id: Uuid,
    starts_at: jiff_sqlx::Timestamp,
    ends_at: jiff_sqlx::Timestamp,
}

#[derive(FromRow)]
struct ActivityClassroomRow {
    activity_id: Uuid,
    classroom_id: Uuid,
}

pub(crate) async fn find_event_ref(
    pool: &PgPool,
    event_id: Uuid,
) -> Result<Option<ActivityEventRef>, ExamError> {
    let row: Option<EventRefRow> = sqlx::query_as(
        "SELECT semester_id, type, status, starts_at, ends_at FROM exam_events WHERE id = $1",
    )
    .bind(event_id)
    .fetch_optional(pool)
    .await?;
    row.map(|r| {
        Ok(ActivityEventRef {
            semester_id: r.semester_id,
            exam_type: ExamType::from_str(&r.exam_type)
                .map_err(|err| ExamError::internal(format!("corrupt event type: {err}")))?,
            status: ExamEventStatus::from_str(&r.status)?,
            starts_at: r.starts_at.to_jiff(),
            ends_at: r.ends_at.to_jiff(),
        })
    })
    .transpose()
}

pub(crate) async fn find_package_status(
    pool: &PgPool,
    package_id: Uuid,
) -> Result<Option<ExamPackageStatus>, ExamError> {
    crate::modules::exam_packages::find_package_status(pool, package_id).await
}

pub(crate) async fn find_by_id(pool: &PgPool, id: Uuid) -> Result<Option<ExamActivity>, ExamError> {
    let sql = format!("SELECT {ACTIVITY_COLS} FROM exam_activities WHERE id = $1");
    let row: Option<ActivityRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await?;
    row.map(ActivityRow::into_entity).transpose()
}

pub(crate) async fn find_by_ids(
    pool: &PgPool,
    ids: &[Uuid],
) -> Result<Vec<ExamActivity>, ExamError> {
    let unique = dedup_uuids(ids.iter().copied());
    if unique.is_empty() {
        return Ok(Vec::new());
    }
    let sql = format!("SELECT {ACTIVITY_COLS} FROM exam_activities WHERE id = ANY($1)");
    let rows: Vec<ActivityRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(&unique)
        .fetch_all(pool)
        .await?;
    rows.into_iter().map(ActivityRow::into_entity).collect()
}

pub(crate) async fn list_by_semester(
    pool: &PgPool,
    semester_id: Uuid,
    category: Option<ExamCategory>,
) -> Result<Vec<ExamActivity>, ExamError> {
    let rows: Vec<ActivityRow> = if let Some(cat) = category {
        let types: Vec<&str> = types_in_category(cat).to_vec();
        let sql = format!(
            "SELECT {ACTIVITY_COLS} FROM exam_activities
             WHERE semester_id = $1 AND type = ANY($2)
             ORDER BY starts_at ASC, id ASC"
        );
        sqlx::query_as(sqlx::AssertSqlSafe(sql))
            .bind(semester_id)
            .bind(&types)
            .fetch_all(pool)
            .await?
    } else {
        let sql = format!(
            "SELECT {ACTIVITY_COLS} FROM exam_activities
             WHERE semester_id = $1
             ORDER BY starts_at ASC, id ASC"
        );
        sqlx::query_as(sqlx::AssertSqlSafe(sql))
            .bind(semester_id)
            .fetch_all(pool)
            .await?
    };
    rows.into_iter().map(ActivityRow::into_entity).collect()
}

pub(crate) async fn list_schedules(
    pool: &PgPool,
    activity_id: Uuid,
) -> Result<Vec<ActivityScheduleSummary>, ExamError> {
    let rows: Vec<ScheduleSummaryRow> = sqlx::query_as(
        "SELECT id, classroom_id, starts_at, ends_at
         FROM exam_schedules
         WHERE activity_id = $1
         ORDER BY starts_at ASC, id ASC",
    )
    .bind(activity_id)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|r| ActivityScheduleSummary {
            id: r.id,
            classroom_id: r.classroom_id,
            starts_at: r.starts_at.to_jiff(),
            ends_at: r.ends_at.to_jiff(),
        })
        .collect())
}

pub(crate) async fn list_schedule_classrooms_by_activities(
    pool: &PgPool,
    activity_ids: &[Uuid],
) -> Result<HashMap<Uuid, Vec<Uuid>>, ExamError> {
    let unique = dedup_uuids(activity_ids.iter().copied());
    if unique.is_empty() {
        return Ok(HashMap::new());
    }
    let rows: Vec<ActivityClassroomRow> = sqlx::query_as(
        "SELECT activity_id, classroom_id FROM exam_schedules WHERE activity_id = ANY($1)",
    )
    .bind(&unique)
    .fetch_all(pool)
    .await?;
    let mut map: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
    for row in rows {
        map.entry(row.activity_id)
            .or_default()
            .push(row.classroom_id);
    }
    Ok(map)
}
