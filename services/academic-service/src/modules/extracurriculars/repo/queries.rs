use std::collections::HashMap;

use service_kit::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::extracurriculars::domain::{
    ExtracurricularDto, ExtracurricularRosterDto, ExtracurricularScheduleDto,
};

#[derive(FromRow)]
struct ExtracurricularRow {
    id: Uuid,
    name: String,
    description: Option<String>,
    supervisor_employee_id: Option<Uuid>,
    member_count: i64,
}

#[derive(FromRow)]
struct ScheduleRow {
    id: Uuid,
    extracurricular_id: Uuid,
    day_of_week: i32,
    start_time: String,
    end_time: String,
    place: Option<String>,
}

#[derive(FromRow)]
struct RosterBaseRow {
    id: Uuid,
    name: String,
    supervisor_employee_id: Option<Uuid>,
}

#[derive(FromRow)]
struct MemberPairRow {
    extracurricular_id: Uuid,
    enrollment_id: Uuid,
}

async fn fetch_schedules_map(
    pool: &PgPool,
    ids: &[Uuid],
) -> Result<HashMap<Uuid, Vec<ExtracurricularScheduleDto>>, AppError> {
    let rows: Vec<ScheduleRow> = sqlx::query_as(
        "SELECT id, extracurricular_id, day_of_week, start_time, end_time, place
         FROM extracurricular_schedules
         WHERE extracurricular_id = ANY($1)
         ORDER BY day_of_week ASC, start_time ASC, id ASC",
    )
    .bind(ids)
    .fetch_all(pool)
    .await?;

    let mut map: HashMap<Uuid, Vec<ExtracurricularScheduleDto>> = HashMap::new();
    for s in rows {
        map.entry(s.extracurricular_id)
            .or_default()
            .push(ExtracurricularScheduleDto {
                id: s.id,
                day_of_week: s.day_of_week,
                start_time: s.start_time,
                end_time: s.end_time,
                place: s.place,
            });
    }
    Ok(map)
}

pub(crate) async fn list_with_counts_and_schedules(
    pool: &PgPool,
    semester_id: Uuid,
) -> Result<Vec<ExtracurricularDto>, AppError> {
    let rows: Vec<ExtracurricularRow> = sqlx::query_as(
        "SELECT e.id, e.name, e.description, e.supervisor_employee_id,
                COALESCE(m.cnt, 0) AS member_count
         FROM extracurriculars e
         LEFT JOIN (
             SELECT extracurricular_id, COUNT(*)::bigint AS cnt
             FROM extracurricular_members
             WHERE semester_id = $1
             GROUP BY extracurricular_id
         ) m ON m.extracurricular_id = e.id
         WHERE e.deleted_at IS NULL
         ORDER BY e.name ASC, e.id ASC",
    )
    .bind(semester_id)
    .fetch_all(pool)
    .await?;

    if rows.is_empty() {
        return Ok(Vec::new());
    }

    let ids: Vec<Uuid> = rows.iter().map(|r| r.id).collect();
    let mut by_extracurricular = fetch_schedules_map(pool, &ids).await?;
    Ok(rows
        .into_iter()
        .map(|row| ExtracurricularDto {
            id: row.id,
            name: row.name,
            description: row.description,
            supervisor_employee_id: row.supervisor_employee_id,
            schedules: by_extracurricular.remove(&row.id).unwrap_or_default(),
            member_count: row.member_count,
        })
        .collect())
}

pub(crate) async fn list_rosters(
    pool: &PgPool,
    semester_id: Uuid,
) -> Result<Vec<ExtracurricularRosterDto>, AppError> {
    let rows: Vec<RosterBaseRow> = sqlx::query_as(
        "SELECT id, name, supervisor_employee_id
         FROM extracurriculars
         WHERE deleted_at IS NULL
         ORDER BY name ASC, id ASC",
    )
    .fetch_all(pool)
    .await?;

    if rows.is_empty() {
        return Ok(Vec::new());
    }

    let ids: Vec<Uuid> = rows.iter().map(|r| r.id).collect();
    let member_rows: Vec<MemberPairRow> = sqlx::query_as(
        "SELECT extracurricular_id, enrollment_id
         FROM extracurricular_members
         WHERE semester_id = $1 AND extracurricular_id = ANY($2)
         ORDER BY enrollment_id ASC",
    )
    .bind(semester_id)
    .bind(&ids)
    .fetch_all(pool)
    .await?;

    let mut by_extracurricular: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
    for m in member_rows {
        by_extracurricular
            .entry(m.extracurricular_id)
            .or_default()
            .push(m.enrollment_id);
    }

    Ok(rows
        .into_iter()
        .map(|row| ExtracurricularRosterDto {
            id: row.id,
            name: row.name,
            supervisor_employee_id: row.supervisor_employee_id,
            enrollment_ids: by_extracurricular.remove(&row.id).unwrap_or_default(),
        })
        .collect())
}

pub(crate) async fn exists_active(pool: &PgPool, id: Uuid) -> Result<bool, AppError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM extracurriculars WHERE id = $1 AND deleted_at IS NULL)",
    )
    .bind(id)
    .fetch_one(pool)
    .await?;
    Ok(exists)
}

pub(crate) async fn find_supervisor_employee_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<Option<Uuid>>, AppError> {
    let row: Option<(Option<Uuid>,)> = sqlx::query_as(
        "SELECT supervisor_employee_id
         FROM extracurriculars
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(|(sup,)| sup))
}

pub(crate) async fn list_members<'a>(
    pool: impl sqlx::Executor<'a, Database = sqlx::Postgres>,
    extracurricular_id: Uuid,
    semester_id: Uuid,
) -> Result<Vec<Uuid>, AppError> {
    let ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT enrollment_id
         FROM extracurricular_members
         WHERE extracurricular_id = $1 AND semester_id = $2
         ORDER BY enrollment_id ASC",
    )
    .bind(extracurricular_id)
    .bind(semester_id)
    .fetch_all(pool)
    .await?;
    Ok(ids)
}
