use std::collections::HashMap;

use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::homeroom::domain::cocurricular_predicate;
use crate::modules::homeroom::dtos::{AbsenceTotalsDto, HomeroomCocurricularDto};
use crate::shared::types::CocurricularLevel;

#[derive(sqlx::FromRow)]
struct ActivityRow {
    dimension: String,
    description: String,
    submitted_scores: Option<serde_json::Value>,
}

#[derive(sqlx::FromRow)]
struct AttendanceBatchRow {
    enrollment_id: Uuid,
    sick: i64,
    excused: i64,
    absent: i64,
}

pub(crate) async fn load_cocurriculars_for_class(
    pool: &PgPool,
    classroom_id: Uuid,
    semester_id: Uuid,
    enrollment_ids: &[Uuid],
) -> Result<(i64, HashMap<Uuid, Vec<HomeroomCocurricularDto>>), AppError> {
    let activities = sqlx::query_as::<_, ActivityRow>(
        "SELECT dimension, description, submitted_scores \
         FROM cocurricular_activities \
         WHERE classroom_id = $1 AND semester_id = $2 \
           AND submitted_at IS NOT NULL AND deleted_at IS NULL \
         ORDER BY created_at ASC, id ASC",
    )
    .bind(classroom_id)
    .bind(semester_id)
    .fetch_all(pool)
    .await?;
    let count = i64::try_from(activities.len()).unwrap_or(i64::MAX);
    if activities.is_empty() || enrollment_ids.is_empty() {
        return Ok((count, HashMap::new()));
    }
    let mut parsed_activities = Vec::with_capacity(activities.len());
    for act in activities {
        let mut levels = HashMap::new();
        if let Some(serde_json::Value::Object(map)) = act.submitted_scores {
            for (k, v) in map {
                if let (Ok(enr_id), Some(code)) = (Uuid::parse_str(&k), v.as_str()) {
                    levels.insert(enr_id, CocurricularLevel::from_db(code)?);
                }
            }
        }
        parsed_activities.push((act.dimension, act.description, levels));
    }
    let mut out = HashMap::with_capacity(enrollment_ids.len());
    for &enr_id in enrollment_ids {
        let mut list = Vec::new();
        for (dimension, description, levels) in &parsed_activities {
            if let Some(&level) = levels.get(&enr_id) {
                list.push(HomeroomCocurricularDto {
                    dimension: dimension.clone(),
                    level,
                    predicate: cocurricular_predicate(level).to_owned(),
                    description: description.clone(),
                });
            }
        }
        out.insert(enr_id, list);
    }
    Ok((count, out))
}

pub(crate) async fn get_attendance_counts_batch(
    pool: &PgPool,
    enrollment_ids: &[Uuid],
) -> Result<HashMap<Uuid, AbsenceTotalsDto>, AppError> {
    if enrollment_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let rows = sqlx::query_as::<_, AttendanceBatchRow>(
        "SELECT enrollment_id, \
         COUNT(*) FILTER (WHERE status = 'SICK') AS sick, \
         COUNT(*) FILTER (WHERE status = 'EXCUSED') AS excused, \
         COUNT(*) FILTER (WHERE status = 'ABSENT') AS absent \
         FROM attendances \
         WHERE enrollment_id = ANY($1) AND deleted_at IS NULL \
         GROUP BY enrollment_id",
    )
    .bind(enrollment_ids)
    .fetch_all(pool)
    .await?;
    let mut out = HashMap::with_capacity(rows.len());
    for row in rows {
        out.insert(
            row.enrollment_id,
            AbsenceTotalsDto {
                sick_days: i32::try_from(row.sick).unwrap_or(i32::MAX),
                excused_days: i32::try_from(row.excused).unwrap_or(i32::MAX),
                absent_days: i32::try_from(row.absent).unwrap_or(i32::MAX),
            },
        );
    }
    Ok(out)
}
