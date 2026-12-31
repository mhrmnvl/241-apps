use std::collections::HashMap;

use service_kit::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::super::dto::{AcademicPublicScheduleDto, RawActiveExtracurricular};

#[derive(FromRow)]
struct ExtracurricularRow {
    id: Uuid,
    name: String,
    description: Option<String>,
}

#[derive(FromRow)]
struct ScheduleRow {
    extracurricular_id: Uuid,
    day_of_week: i32,
    start_time: String,
    end_time: String,
    place: Option<String>,
}

async fn fetch_schedules(
    pool: &PgPool,
) -> Result<HashMap<Uuid, Vec<AcademicPublicScheduleDto>>, AppError> {
    let rows: Vec<ScheduleRow> = sqlx::query_as(
        "SELECT s.extracurricular_id, s.day_of_week, s.start_time, s.end_time, s.place
         FROM extracurricular_schedules s
         INNER JOIN extracurriculars e ON e.id = s.extracurricular_id
         WHERE e.deleted_at IS NULL
         ORDER BY s.day_of_week ASC, s.start_time ASC, s.id ASC",
    )
    .fetch_all(pool)
    .await?;
    let mut by_extracurricular: HashMap<Uuid, Vec<AcademicPublicScheduleDto>> = HashMap::new();
    for row in rows {
        by_extracurricular
            .entry(row.extracurricular_id)
            .or_default()
            .push(AcademicPublicScheduleDto {
                day_of_week: row.day_of_week,
                start_time: row.start_time,
                end_time: row.end_time,
                place: row.place,
            });
    }
    Ok(by_extracurricular)
}

pub(super) async fn fetch_active_extracurriculars(
    pool: &PgPool,
) -> Result<Vec<RawActiveExtracurricular>, AppError> {
    let rows: Vec<ExtracurricularRow> = sqlx::query_as(
        "SELECT id, name, description
         FROM extracurriculars
         WHERE deleted_at IS NULL
         ORDER BY name ASC",
    )
    .fetch_all(pool)
    .await?;
    let mut schedules = fetch_schedules(pool).await?;
    Ok(rows
        .into_iter()
        .map(|row| RawActiveExtracurricular {
            id: row.id,
            name: row.name,
            description: row.description,
            schedules: schedules.remove(&row.id).unwrap_or_default(),
        })
        .collect())
}
