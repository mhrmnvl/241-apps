use jiff::{SignedDuration, Timestamp};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_activities::domain::{ActivityStatus, AutoStatusReason, ExamActivity};

use super::{ACTIVITY_COLS, ActivityRow, write_audit_tx};

const MAX_LEAD_MINUTES: i64 = 60;

pub(crate) async fn find_due_for_advance(
    pool: &PgPool,
    now: Timestamp,
) -> Result<Vec<ExamActivity>, ExamError> {
    let sql = format!(
        "SELECT {ACTIVITY_COLS} FROM exam_activities
         WHERE auto_status = TRUE
           AND (
             (status = 'SCHEDULED' AND starts_at <= $1)
             OR (status = 'ACTIVE' AND ends_at <= $2)
           )
         ORDER BY starts_at ASC, id ASC"
    );
    let rows: Vec<ActivityRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(jiff_sqlx::Timestamp::from(
            now + SignedDuration::from_mins(MAX_LEAD_MINUTES),
        ))
        .bind(jiff_sqlx::Timestamp::from(now))
        .fetch_all(pool)
        .await?;
    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        let id = row.id;
        match row.into_entity() {
            Ok(activity) => out.push(activity),
            Err(err) => {
                tracing::error!(
                    activity_id = %id,
                    error = %err,
                    "Kebijakan kegiatan tidak valid, dilewati"
                );
            }
        }
    }
    Ok(out)
}

pub(crate) async fn update_status_if(
    pool: &PgPool,
    id: Uuid,
    expected: ActivityStatus,
    next: ActivityStatus,
    actor_id: Uuid,
    reason: AutoStatusReason,
    require_no_regular_in_progress: bool,
) -> Result<bool, ExamError> {
    let mut tx = pool.begin().await?;
    let sql = if require_no_regular_in_progress {
        "UPDATE exam_activities SET status = $3, updated_at = NOW()
         WHERE id = $1
           AND status = $2
           AND auto_status = TRUE
           AND NOT EXISTS (
               SELECT 1
               FROM exam_sessions s
               JOIN exam_schedules sc ON sc.id = s.schedule_id
               WHERE sc.activity_id = exam_activities.id
                 AND sc.kind = 'REGULAR'
                 AND s.status = 'IN_PROGRESS'
           )"
    } else {
        "UPDATE exam_activities SET status = $3, updated_at = NOW()
         WHERE id = $1 AND status = $2 AND auto_status = TRUE"
    };
    let res = sqlx::query(sql)
        .bind(id)
        .bind(expected.as_str())
        .bind(next.as_str())
        .execute(&mut *tx)
        .await?;
    if res.rows_affected() == 0 {
        return Ok(false);
    }
    write_audit_tx(
        &mut tx,
        id,
        actor_id,
        "AUTO_STATUS",
        Some(json!({ "status": expected })),
        Some(json!({ "status": next, "reason": reason })),
    )
    .await?;
    tx.commit().await?;
    Ok(true)
}
