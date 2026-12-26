use std::collections::HashMap;

use service_kit::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::homeroom::dto::HomeroomCocurricularDto;
use crate::shared::report_card_personal_data::cocurricular_predicate;
use crate::shared::types::CocurricularLevel;

#[derive(sqlx::FromRow)]
struct ActivityRow {
    dimension: String,
    description: String,
    submitted_scores: Option<serde_json::Value>,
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
