use std::collections::HashMap;

use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::homeroom::domain::cocurricular_predicate;
use crate::modules::homeroom::dtos::{AbsenceTotalsDto, HomeroomCocurricularDto};
use crate::shared::types::CocurricularLevel;

#[derive(sqlx::FromRow)]
struct ActivityRow {
    id: Uuid,
    dimension: String,
    description: String,
}

#[derive(sqlx::FromRow)]
struct CocurrScoreRow {
    activity_id: Uuid,
    enrollment_id: Uuid,
    level: String,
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
        "SELECT id, dimension, description \
         FROM cocurricular_activities \
         WHERE classroom_id = $1 AND semester_id = $2 AND deleted_at IS NULL \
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
    let activity_ids: Vec<Uuid> = activities.iter().map(|a| a.id).collect();
    let scores = sqlx::query_as::<_, CocurrScoreRow>(
        "SELECT activity_id, enrollment_id, level \
         FROM cocurricular_scores \
         WHERE activity_id = ANY($1) AND enrollment_id = ANY($2)",
    )
    .bind(&activity_ids)
    .bind(enrollment_ids)
    .fetch_all(pool)
    .await?;
    let mut score_map: HashMap<(Uuid, Uuid), CocurricularLevel> =
        HashMap::with_capacity(scores.len());
    for row in scores {
        score_map.insert(
            (row.activity_id, row.enrollment_id),
            CocurricularLevel::from_db(&row.level)?,
        );
    }
    let mut out = HashMap::with_capacity(enrollment_ids.len());
    for &enr_id in enrollment_ids {
        let mut list = Vec::new();
        for act in &activities {
            if let Some(&level) = score_map.get(&(act.id, enr_id)) {
                list.push(HomeroomCocurricularDto {
                    dimension: act.dimension.clone(),
                    level,
                    predicate: cocurricular_predicate(level).to_owned(),
                    description: act.description.clone(),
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
