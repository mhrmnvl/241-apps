use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::assessment::domain::WeightEntry;
use crate::shared::types::AssessmentType;

#[derive(sqlx::FromRow)]
struct WeightRow {
    #[sqlx(rename = "type")]
    assessment_type: String,
    weight: f64,
}

pub(crate) async fn find_weights_by_assignment(
    pool: &PgPool,
    teaching_assignment_id: Uuid,
) -> Result<Vec<WeightEntry>, AppError> {
    let rows = sqlx::query_as::<_, WeightRow>(
        "SELECT type, weight FROM assessment_weights \
         WHERE teaching_assignment_id = $1 \
         ORDER BY type ASC",
    )
    .bind(teaching_assignment_id)
    .fetch_all(pool)
    .await?;
    rows.into_iter()
        .map(|row| {
            Ok(WeightEntry {
                assessment_type: AssessmentType::from_db(&row.assessment_type)?,
                weight: row.weight,
            })
        })
        .collect()
}

pub(crate) async fn replace_weights_tx(
    pool: &PgPool,
    teaching_assignment_id: Uuid,
    weights: &[WeightEntry],
) -> Result<Vec<WeightEntry>, AppError> {
    let mut tx = pool.begin().await?;
    sqlx::query("DELETE FROM assessment_weights WHERE teaching_assignment_id = $1")
        .bind(teaching_assignment_id)
        .execute(&mut *tx)
        .await?;
    for entry in weights {
        sqlx::query(
            "INSERT INTO assessment_weights (teaching_assignment_id, type, weight) \
             VALUES ($1, $2, $3)",
        )
        .bind(teaching_assignment_id)
        .bind(entry.assessment_type.as_str())
        .bind(entry.weight)
        .execute(&mut *tx)
        .await?;
    }
    let rows = sqlx::query_as::<_, WeightRow>(
        "SELECT type, weight FROM assessment_weights \
         WHERE teaching_assignment_id = $1 \
         ORDER BY type ASC",
    )
    .bind(teaching_assignment_id)
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;
    rows.into_iter()
        .map(|row| {
            Ok(WeightEntry {
                assessment_type: AssessmentType::from_db(&row.assessment_type)?,
                weight: row.weight,
            })
        })
        .collect()
}
