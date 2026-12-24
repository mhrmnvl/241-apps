use platform_core::error::AppError;
use serde_json::{Value, json};
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::exam_activities::domain::{
    ExamActivity, ExamOfflineKind, NewExamActivity, assert_can_attach_package,
};

use super::{
    ACTIVITY_COLS, ActivityRow, create_schedules_tx, missing_classrooms_tx, write_audit_tx,
};

async fn insert_activity_tx(
    tx: &mut Transaction<'_, Postgres>,
    input: &NewExamActivity,
    policy_json: &Value,
) -> Result<ExamActivity, AppError> {
    let sql = format!(
        "INSERT INTO exam_activities (
            semester_id, event_id, grade_id, subject_id, package_id, type,
            token_mode, preset_id, policy, starts_at, ends_at, duration_minutes,
            delivery_mode, offline_kind, max_score, auto_status, created_by_id
         ) VALUES (
            $1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17
         ) RETURNING {ACTIVITY_COLS}"
    );
    let row: ActivityRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(input.semester_id)
        .bind(input.event_id)
        .bind(input.grade_id)
        .bind(input.subject_id)
        .bind(input.package_id)
        .bind(input.exam_type.as_str())
        .bind(input.token_mode.as_str())
        .bind(input.preset_id)
        .bind(policy_json)
        .bind(jiff_sqlx::Timestamp::from(input.starts_at))
        .bind(jiff_sqlx::Timestamp::from(input.ends_at))
        .bind(input.duration_minutes)
        .bind(input.delivery_mode.as_str())
        .bind(input.offline_kind.map(ExamOfflineKind::as_str))
        .bind(input.max_score)
        .bind(input.auto_status)
        .bind(input.created_by_id)
        .fetch_one(&mut **tx)
        .await?;
    row.into_entity()
}

pub(crate) async fn create(
    pool: &PgPool,
    input: &NewExamActivity,
    classroom_ids: &[Uuid],
    actor_id: Uuid,
) -> Result<ExamActivity, AppError> {
    let policy_json =
        serde_json::to_value(input.policy).map_err(|e| AppError::internal(e.to_string()))?;
    let mut tx = pool.begin().await?;
    let created = insert_activity_tx(&mut tx, input, &policy_json).await?;
    if input.package_id.is_some() {
        create_schedules_tx(&mut tx, &created, input.package_id, classroom_ids).await?;
    }
    write_audit_tx(
        &mut tx,
        created.id,
        actor_id,
        "CREATE_ACTIVITY",
        None,
        Some(json!({
            "id": created.id,
            "type": created.exam_type,
            "packageId": created.package_id,
            "deliveryMode": created.delivery_mode,
            "status": created.status
        })),
    )
    .await?;
    tx.commit().await?;
    Ok(created)
}

pub(crate) async fn attach_package(
    pool: &PgPool,
    activity_id: Uuid,
    package_id: Uuid,
    classroom_ids: &[Uuid],
    actor_id: Uuid,
) -> Result<Option<ExamActivity>, AppError> {
    let mut tx = pool.begin().await?;
    let lock_sql = format!("SELECT {ACTIVITY_COLS} FROM exam_activities WHERE id = $1 FOR UPDATE");
    let Some(before_row) = sqlx::query_as::<_, ActivityRow>(sqlx::AssertSqlSafe(lock_sql))
        .bind(activity_id)
        .fetch_optional(&mut *tx)
        .await?
    else {
        return Ok(None);
    };
    let before = before_row.into_entity()?;
    assert_can_attach_package(before.delivery_mode, before.package_id)?;
    let upd_sql = format!(
        "UPDATE exam_activities SET package_id = $2, updated_at = now()
         WHERE id = $1 RETURNING {ACTIVITY_COLS}"
    );
    let updated = sqlx::query_as::<_, ActivityRow>(sqlx::AssertSqlSafe(upd_sql))
        .bind(activity_id)
        .bind(package_id)
        .fetch_one(&mut *tx)
        .await?
        .into_entity()?;
    sqlx::query(
        "UPDATE exam_schedules SET package_id = $2, updated_at = now()
         WHERE activity_id = $1 AND kind = 'REGULAR' AND package_id IS NULL",
    )
    .bind(activity_id)
    .bind(package_id)
    .execute(&mut *tx)
    .await?;
    let missing = missing_classrooms_tx(&mut tx, activity_id, classroom_ids).await?;
    create_schedules_tx(&mut tx, &updated, Some(package_id), &missing).await?;
    write_audit_tx(
        &mut tx,
        activity_id,
        actor_id,
        "ATTACH_PACKAGE",
        Some(json!({ "packageId": before.package_id })),
        Some(json!({ "packageId": package_id })),
    )
    .await?;
    tx.commit().await?;
    Ok(Some(updated))
}

pub(crate) async fn assign_classrooms(
    pool: &PgPool,
    activity_id: Uuid,
    classroom_ids: &[Uuid],
) -> Result<Option<()>, AppError> {
    let mut tx = pool.begin().await?;
    let lock_sql = format!("SELECT {ACTIVITY_COLS} FROM exam_activities WHERE id = $1 FOR UPDATE");
    let Some(row) = sqlx::query_as::<_, ActivityRow>(sqlx::AssertSqlSafe(lock_sql))
        .bind(activity_id)
        .fetch_optional(&mut *tx)
        .await?
    else {
        return Ok(None);
    };
    let activity = row.into_entity()?;
    let missing = missing_classrooms_tx(&mut tx, activity_id, classroom_ids).await?;
    create_schedules_tx(&mut tx, &activity, activity.package_id, &missing).await?;
    tx.commit().await?;
    Ok(Some(()))
}
