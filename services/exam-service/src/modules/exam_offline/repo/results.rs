use jiff::{SignedDuration, Timestamp};
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_offline::domain::{
    OfflinePublicationStatus, OfflineResult, PublicationEdit, publication_after_edit,
};

use super::{OfflineResultRow, RESULT_COLS};

fn monotonic_timestamp(requested: Timestamp, previous: Option<Timestamp>) -> Timestamp {
    let truncated = crate::shared::trunc_micros(requested);
    match previous.map(crate::shared::trunc_micros) {
        Some(prev) if truncated <= prev => prev + SignedDuration::from_micros(1),
        _ => truncated,
    }
}

pub(crate) struct OfflineScoreWrite {
    pub(crate) schedule_id: Uuid,
    pub(crate) student_id: Uuid,
    pub(crate) raw_score: Option<f64>,
    pub(crate) note: Option<String>,
    pub(crate) entered_by_id: Uuid,
    pub(crate) entered_at: Timestamp,
}

pub(crate) async fn list_by_schedules(
    pool: &PgPool,
    schedule_ids: &[Uuid],
) -> Result<Vec<OfflineResult>, ExamError> {
    if schedule_ids.is_empty() {
        return Ok(Vec::new());
    }
    let sql = format!(
        "SELECT {RESULT_COLS}
         FROM exam_offline_results
         WHERE schedule_id = ANY($1)
         ORDER BY schedule_id ASC, id ASC"
    );
    let rows: Vec<OfflineResultRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(schedule_ids)
        .fetch_all(pool)
        .await?;
    rows.into_iter().map(TryInto::try_into).collect()
}

async fn upsert_result_tx(
    tx: &mut Transaction<'_, Postgres>,
    input: &OfflineScoreWrite,
    note: &str,
    pub_edit: PublicationEdit,
    entered_at: Timestamp,
) -> Result<OfflineResult, ExamError> {
    let reset_pub = pub_edit != PublicationEdit::Keep;
    let pub_status = match pub_edit {
        PublicationEdit::Requeue => Some(OfflinePublicationStatus::Pending.as_str()),
        PublicationEdit::Keep | PublicationEdit::Clear => None,
    };
    let sql = format!(
        "INSERT INTO exam_offline_results
         (schedule_id, student_id, raw_score, note, entered_by_id, entered_at,
          publication_status, publication_attempts, publication_error, last_attempt_at, sent_at)
         VALUES ($1, $2, $3, $4, $5, $6, $7, 0, NULL, NULL, NULL)
         ON CONFLICT (schedule_id, student_id) DO UPDATE SET
             raw_score = EXCLUDED.raw_score,
             note = EXCLUDED.note,
             entered_by_id = EXCLUDED.entered_by_id,
             entered_at = EXCLUDED.entered_at,
             publication_status = CASE WHEN $8 THEN $7 ELSE exam_offline_results.publication_status END,
             publication_attempts = CASE WHEN $8 THEN 0 ELSE exam_offline_results.publication_attempts END,
             publication_error = CASE WHEN $8 THEN NULL ELSE exam_offline_results.publication_error END,
             last_attempt_at = CASE WHEN $8 THEN NULL ELSE exam_offline_results.last_attempt_at END,
             sent_at = CASE WHEN $8 THEN NULL ELSE exam_offline_results.sent_at END,
             updated_at = NOW()
         RETURNING {RESULT_COLS}"
    );
    let row: OfflineResultRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(input.schedule_id)
        .bind(input.student_id)
        .bind(input.raw_score)
        .bind(note)
        .bind(input.entered_by_id)
        .bind(jiff_sqlx::Timestamp::from(entered_at))
        .bind(pub_status)
        .bind(reset_pub)
        .fetch_one(&mut **tx)
        .await?;
    row.try_into()
}

pub(crate) async fn save_offline_result_atomic(
    pool: &PgPool,
    input: &OfflineScoreWrite,
) -> Result<OfflineResult, ExamError> {
    let mut tx = pool.begin().await?;
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1), hashtext($2))")
        .bind(input.schedule_id.to_string())
        .bind(input.student_id.to_string())
        .execute(&mut *tx)
        .await?;
    let lock_sql = format!(
        "SELECT {RESULT_COLS}
         FROM exam_offline_results
         WHERE schedule_id = $1 AND student_id = $2
         FOR UPDATE"
    );
    let existing_row: Option<OfflineResultRow> = sqlx::query_as(sqlx::AssertSqlSafe(lock_sql))
        .bind(input.schedule_id)
        .bind(input.student_id)
        .fetch_optional(&mut *tx)
        .await?;
    let existing: Option<OfflineResult> = existing_row.map(TryInto::try_into).transpose()?;
    if input.raw_score.is_none()
        && existing.as_ref().and_then(|e| e.publication_status)
            == Some(OfflinePublicationStatus::Sent)
    {
        return Err(ExamError::conflict(
            "OFFLINE_SCORE_PUBLISHED",
            "Nilai sudah terkirim; ganti dengan nilai baru",
        ));
    }
    let note = match input.note.as_deref() {
        Some(n) => n.to_owned(),
        None => existing
            .as_ref()
            .map_or_else(String::new, |e| e.note.clone()),
    };
    let pub_patch = publication_after_edit(
        existing.as_ref().and_then(|e| e.raw_score),
        existing.as_ref().and_then(|e| e.publication_status),
        input.raw_score,
    );
    let entered_at = monotonic_timestamp(input.entered_at, existing.as_ref().map(|e| e.entered_at));
    let saved = upsert_result_tx(&mut tx, input, &note, pub_patch, entered_at).await?;
    tx.commit().await?;
    Ok(saved)
}

#[cfg(test)]
mod tests {
    use jiff::{SignedDuration, Timestamp};
    use sqlx::PgPool;
    use uuid::Uuid;

    use super::*;
    use crate::modules::exam_offline::repo::publications::mark_sent;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[sqlx::test(migrations = "./migrations")]
    async fn save_offline_result_with_same_entered_at_bumps_monotonically_and_defeats_stale_cas(
        pool: PgPool,
    ) -> TestResult {
        let actor_id = Uuid::new_v4();
        let semester_id = Uuid::new_v4();
        let event_id = Uuid::new_v4();
        let activity_id = Uuid::new_v4();
        let schedule_id = Uuid::new_v4();
        let student_id = Uuid::new_v4();
        let t0 = crate::shared::trunc_micros(Timestamp::now());

        sqlx::query(
            "INSERT INTO exam_events (id, semester_id, name, type, starts_at, ends_at, status, created_by_id)
             VALUES ($1, $2, 'E', 'MIDTERM', $3, $4, 'ACTIVE', $5)",
        )
        .bind(event_id)
        .bind(semester_id)
        .bind(jiff_sqlx::Timestamp::from(t0 - SignedDuration::from_hours(24)))
        .bind(jiff_sqlx::Timestamp::from(t0 + SignedDuration::from_hours(24)))
        .bind(actor_id)
        .execute(&pool)
        .await?;
        sqlx::query(
            "INSERT INTO exam_activities
             (id, semester_id, event_id, grade_id, subject_id, type, policy, starts_at, ends_at,
              duration_minutes, delivery_mode, offline_kind, max_score, status, created_by_id)
             VALUES ($1, $2, $3, $4, $5, 'MIDTERM', '{}'::jsonb, $6, $7, 90, 'OFFLINE', 'WRITTEN', 50, 'ACTIVE', $8)",
        )
        .bind(activity_id)
        .bind(semester_id)
        .bind(event_id)
        .bind(Uuid::new_v4())
        .bind(Uuid::new_v4())
        .bind(jiff_sqlx::Timestamp::from(t0 - SignedDuration::from_hours(2)))
        .bind(jiff_sqlx::Timestamp::from(t0 + SignedDuration::from_hours(2)))
        .bind(actor_id)
        .execute(&pool)
        .await?;
        sqlx::query(
            "INSERT INTO exam_schedules
             (id, package_id, delivery_mode, classroom_id, semester_id, event_id, starts_at, ends_at,
              duration_minutes, type, activity_id, created_by_id)
             VALUES ($1, NULL, 'OFFLINE', $2, $3, $4, $5, $6, 90, 'MIDTERM', $7, $8)",
        )
        .bind(schedule_id)
        .bind(Uuid::new_v4())
        .bind(semester_id)
        .bind(event_id)
        .bind(jiff_sqlx::Timestamp::from(t0 - SignedDuration::from_hours(2)))
        .bind(jiff_sqlx::Timestamp::from(t0 + SignedDuration::from_hours(2)))
        .bind(activity_id)
        .bind(actor_id)
        .execute(&pool)
        .await?;
        sqlx::query(
            "INSERT INTO exam_offline_results
             (schedule_id, student_id, raw_score, note, entered_by_id, entered_at,
              publication_status, sent_at)
             VALUES ($1, $2, 40.0, '', $3, $4, 'PENDING', NULL)",
        )
        .bind(schedule_id)
        .bind(student_id)
        .bind(actor_id)
        .bind(jiff_sqlx::Timestamp::from(t0))
        .execute(&pool)
        .await?;

        let saved = save_offline_result_atomic(
            &pool,
            &OfflineScoreWrite {
                schedule_id,
                student_id,
                raw_score: Some(48.0),
                note: None,
                entered_by_id: actor_id,
                entered_at: t0,
            },
        )
        .await?;
        assert_eq!(saved.entered_at, t0 + SignedDuration::from_micros(1));
        assert!(!mark_sent(&pool, saved.id, t0, t0).await?);

        let st: Option<String> =
            sqlx::query_scalar("SELECT publication_status FROM exam_offline_results WHERE id = $1")
                .bind(saved.id)
                .fetch_one(&pool)
                .await?;
        assert_eq!(st.as_deref(), Some("PENDING"));

        assert!(mark_sent(&pool, saved.id, t0, saved.entered_at).await?);
        let requeued = save_offline_result_atomic(
            &pool,
            &OfflineScoreWrite {
                schedule_id,
                student_id,
                raw_score: Some(49.0),
                note: None,
                entered_by_id: actor_id,
                entered_at: t0,
            },
        )
        .await?;
        assert_eq!(
            requeued.publication_status,
            Some(OfflinePublicationStatus::Pending)
        );
        assert_eq!(requeued.sent_at, None);
        assert_eq!(requeued.entered_at, t0 + SignedDuration::from_micros(2));
        Ok(())
    }
}
