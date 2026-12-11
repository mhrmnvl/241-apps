use std::collections::HashMap;
use std::str::FromStr;

use serde_json::Value;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_activities::domain::PolicyPresetRecord;
use crate::shared::policy::{ExamType, default_policy, parse_policy};

const ORDERED_TYPES: [ExamType; 4] = [
    ExamType::Daily,
    ExamType::Assignment,
    ExamType::Midterm,
    ExamType::Final,
];

#[derive(FromRow)]
struct PresetRow {
    id: Uuid,
    name: String,
    policy: Value,
    updated_at: jiff_sqlx::Timestamp,
}

pub(crate) async fn find_preset(
    pool: &PgPool,
    exam_type: ExamType,
) -> Result<Option<(Uuid, Value)>, ExamError> {
    let row: Option<(Uuid, Value)> =
        sqlx::query_as("SELECT id, policy FROM exam_policy_presets WHERE name = $1")
            .bind(exam_type.as_str())
            .fetch_optional(pool)
            .await?;
    Ok(row)
}

pub(crate) async fn list_presets(pool: &PgPool) -> Result<Vec<PolicyPresetRecord>, ExamError> {
    let names: Vec<&str> = ORDERED_TYPES.iter().map(|t| t.as_str()).collect();
    let rows: Vec<PresetRow> = sqlx::query_as(
        "SELECT id, name, policy, updated_at FROM exam_policy_presets WHERE name = ANY($1)",
    )
    .bind(&names)
    .fetch_all(pool)
    .await?;
    let mut by_type = HashMap::with_capacity(rows.len());
    for row in rows {
        let exam_type = ExamType::from_str(&row.name)
            .map_err(|err| ExamError::internal(format!("corrupt preset name: {err}")))?;
        by_type.insert(exam_type, row);
    }
    let mut out = Vec::with_capacity(ORDERED_TYPES.len());
    for exam_type in ORDERED_TYPES {
        if let Some(row) = by_type.remove(&exam_type) {
            out.push(PolicyPresetRecord {
                id: row.id,
                exam_type,
                policy: parse_policy(&row.policy, default_policy(exam_type))
                    .map_err(|err| ExamError::internal(format!("corrupt preset policy: {err}")))?,
                updated_at: row.updated_at.to_jiff(),
            });
        }
    }
    Ok(out)
}

pub(crate) async fn update_preset(
    pool: &PgPool,
    exam_type: ExamType,
    patch: &Value,
) -> Result<Option<PolicyPresetRecord>, ExamError> {
    let mut tx = pool.begin().await?;
    let Some(locked) = sqlx::query_as::<_, PresetRow>(
        "SELECT id, name, policy, updated_at FROM exam_policy_presets WHERE name = $1 FOR UPDATE",
    )
    .bind(exam_type.as_str())
    .fetch_optional(&mut *tx)
    .await?
    else {
        return Ok(None);
    };
    let before = parse_policy(&locked.policy, default_policy(exam_type))
        .map_err(|err| ExamError::internal(format!("corrupt stored preset policy: {err}")))?;
    let merged = parse_policy(patch, before)?;
    let policy_json =
        serde_json::to_value(merged).map_err(|e| ExamError::internal(e.to_string()))?;
    let updated: PresetRow = sqlx::query_as(
        "UPDATE exam_policy_presets SET policy = $2, updated_at = NOW()
         WHERE name = $1
         RETURNING id, name, policy, updated_at",
    )
    .bind(exam_type.as_str())
    .bind(&policy_json)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(Some(PolicyPresetRecord {
        id: updated.id,
        exam_type,
        policy: merged,
        updated_at: updated.updated_at.to_jiff(),
    }))
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;
    use jiff::SignedDuration;
    use platform_core::error::AppError;
    use serde_json::json;
    use sqlx::PgPool;
    use uuid::Uuid;

    use super::*;
    use crate::modules::exam_activities::repo::{ActivityRow, read};

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[sqlx::test(migrations = "./migrations")]
    async fn corrupt_stored_policy_and_activity_return_internal_500_while_bad_patch_returns_400(
        pool: PgPool,
    ) -> TestResult {
        let bad_patch = update_preset(&pool, ExamType::Daily, &json!({ "violationLimit": 0 }))
            .await
            .err()
            .ok_or("expected 400 on bad patch")?;
        assert_eq!(bad_patch.status_code(), StatusCode::BAD_REQUEST);

        sqlx::query(
            "UPDATE exam_policy_presets SET policy = '{\"violationLimit\": 0}'::jsonb WHERE name = 'DAILY'",
        )
        .execute(&pool)
        .await?;

        let list_err = list_presets(&pool)
            .await
            .err()
            .ok_or("expected 500 on corrupt preset list")?;
        assert!(matches!(
            list_err,
            ExamError::Platform(AppError::Internal { .. })
        ));
        assert_eq!(list_err.status_code(), StatusCode::INTERNAL_SERVER_ERROR);

        let upd_err = update_preset(&pool, ExamType::Daily, &json!({ "allowWeb": false }))
            .await
            .err()
            .ok_or("expected 500 on corrupt stored preset")?;
        assert!(matches!(
            upd_err,
            ExamError::Platform(AppError::Internal { .. })
        ));
        assert_eq!(upd_err.status_code(), StatusCode::INTERNAL_SERVER_ERROR);

        let act_id = Uuid::new_v4();
        let now = jiff::Timestamp::now();
        sqlx::query(
            "INSERT INTO exam_activities
             (id, semester_id, grade_id, subject_id, type, policy, starts_at, ends_at,
              duration_minutes, created_by_id)
             VALUES ($1, $2, $3, $4, 'DAILY', '{\"violationLimit\": 0}'::jsonb, $5, $6, 60, $7)",
        )
        .bind(act_id)
        .bind(Uuid::new_v4())
        .bind(Uuid::new_v4())
        .bind(Uuid::new_v4())
        .bind(jiff_sqlx::Timestamp::from(now))
        .bind(jiff_sqlx::Timestamp::from(
            now + SignedDuration::from_hours(1),
        ))
        .bind(Uuid::new_v4())
        .execute(&pool)
        .await?;

        let act_err = read::find_by_id(&pool, act_id)
            .await
            .err()
            .ok_or("expected 500 on corrupt activity policy")?;
        assert!(matches!(
            act_err,
            ExamError::Platform(AppError::Internal { .. })
        ));
        assert_eq!(act_err.status_code(), StatusCode::INTERNAL_SERVER_ERROR);

        let bogus_row = ActivityRow {
            id: Uuid::new_v4(),
            semester_id: Uuid::new_v4(),
            event_id: None,
            grade_id: Uuid::new_v4(),
            subject_id: Uuid::new_v4(),
            package_id: None,
            exam_type: "BOGUS".to_owned(),
            token_mode: "ROTATING".to_owned(),
            token_rotation: 0,
            preset_id: None,
            policy: json!({}),
            starts_at: jiff_sqlx::Timestamp::from(now),
            ends_at: jiff_sqlx::Timestamp::from(now + SignedDuration::from_hours(1)),
            duration_minutes: 60,
            delivery_mode: "ONLINE".to_owned(),
            offline_kind: None,
            max_score: 100.0,
            auto_status: true,
            status: "DRAFT".to_owned(),
            created_by_id: Uuid::new_v4(),
        };
        let row_err = bogus_row
            .into_entity()
            .err()
            .ok_or("expected 500 on corrupt exam_type")?;
        assert!(matches!(
            row_err,
            ExamError::Platform(AppError::Internal { .. })
        ));
        Ok(())
    }
}
