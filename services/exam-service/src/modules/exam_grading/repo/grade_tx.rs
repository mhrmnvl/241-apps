use jiff::{SignedDuration, Timestamp};
use platform_core::error::AppError;
use serde_json::json;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_grading::domain::validate_grade_input;
use crate::modules::exam_sessions::{
    ExamAnswerRecord, ExamSession, ExamSessionStatus, session_status_str,
};
use crate::modules::questions::{ExamAnswerForScoring, PaperSource, compute_session_result};

use super::{ANSWER_COLS, AnswerRow, SESSION_COLS, SessionRow};

pub(crate) struct GradeAnswerWrite<'a> {
    pub(crate) session_id: Uuid,
    pub(crate) source: &'a PaperSource,
    pub(crate) score: f64,
    pub(crate) note: Option<&'a str>,
    pub(crate) graded_by_id: Uuid,
    pub(crate) at: Timestamp,
}

fn monotonic_timestamp(requested: Timestamp, previous: Option<Timestamp>) -> Timestamp {
    let truncated = crate::shared::trunc_micros(requested);
    match previous.map(crate::shared::trunc_micros) {
        Some(prev) if truncated <= prev => prev + SignedDuration::from_micros(1),
        _ => truncated,
    }
}

async fn find_answer_tx(
    tx: &mut Transaction<'_, Postgres>,
    session_id: Uuid,
    question_id: Uuid,
) -> Result<Option<ExamAnswerRecord>, ExamError> {
    let sql = format!(
        "SELECT {ANSWER_COLS} FROM exam_answers WHERE session_id = $1 AND question_id = $2"
    );
    let row: Option<AnswerRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(session_id)
        .bind(question_id)
        .fetch_optional(&mut **tx)
        .await?;
    row.map(TryInto::try_into).transpose()
}

async fn upsert_graded_answer_tx(
    tx: &mut Transaction<'_, Postgres>,
    input: &GradeAnswerWrite<'_>,
    note: Option<&str>,
    at: Timestamp,
) -> Result<ExamAnswerRecord, ExamError> {
    let q_id = input.source.question_id;
    let client_id = format!("paper-{q_id}");
    let sql = format!(
        "INSERT INTO exam_answers
         (session_id, question_id, answer, client_id, score, grade_note, graded_by_id, graded_at)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
         ON CONFLICT (session_id, question_id) DO UPDATE SET
             score = EXCLUDED.score,
             grade_note = EXCLUDED.grade_note,
             graded_by_id = EXCLUDED.graded_by_id,
             graded_at = EXCLUDED.graded_at,
             updated_at = NOW()
         RETURNING {ANSWER_COLS}"
    );
    let row: AnswerRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(input.session_id)
        .bind(q_id)
        .bind(json!({ "text": "" }))
        .bind(client_id)
        .bind(input.score)
        .bind(note)
        .bind(input.graded_by_id)
        .bind(jiff_sqlx::Timestamp::from(at))
        .fetch_one(&mut **tx)
        .await?;
    row.try_into()
}

async fn load_scoring_answers_tx(
    tx: &mut Transaction<'_, Postgres>,
    session_id: Uuid,
) -> Result<Vec<ExamAnswerForScoring>, ExamError> {
    let ans_sql = format!(
        "SELECT {ANSWER_COLS} FROM exam_answers WHERE session_id = $1 ORDER BY created_at ASC, id ASC"
    );
    let raw_answers: Vec<AnswerRow> = sqlx::query_as(sqlx::AssertSqlSafe(ans_sql))
        .bind(session_id)
        .fetch_all(&mut **tx)
        .await?;
    raw_answers
        .into_iter()
        .map(|row| {
            let rec: ExamAnswerRecord = row.try_into()?;
            Ok(ExamAnswerForScoring {
                id: rec.id,
                question_id: rec.question_id,
                answer: rec.answer,
                score: rec.score,
                graded_at: rec.graded_at,
            })
        })
        .collect()
}

async fn queue_score_publication_tx(
    tx: &mut Transaction<'_, Postgres>,
    session_id: Uuid,
) -> Result<(), ExamError> {
    sqlx::query(
        "INSERT INTO score_publications (session_id)
         VALUES ($1)
         ON CONFLICT (session_id) DO UPDATE SET
             status = 'PENDING',
             attempts = 0,
             permanent_failures = 0,
             last_error = NULL,
             last_attempt_at = NULL,
             sent_at = NULL,
             updated_at = NOW()",
    )
    .bind(session_id)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

async fn lock_finished_session_tx(
    tx: &mut Transaction<'_, Postgres>,
    session_id: Uuid,
) -> Result<Option<ExamSession>, ExamError> {
    let lock_sql = format!("SELECT {SESSION_COLS} FROM exam_sessions WHERE id = $1 FOR UPDATE");
    let current_row: Option<SessionRow> = sqlx::query_as(sqlx::AssertSqlSafe(lock_sql))
        .bind(session_id)
        .fetch_optional(&mut **tx)
        .await?;
    let Some(current_row) = current_row else {
        return Ok(None);
    };
    let current: ExamSession = current_row.try_into()?;
    if current.status == ExamSessionStatus::InProgress {
        return Err(ExamError::Platform(AppError::Conflict {
            code: None,
            message: "Sesi ujian belum selesai".to_owned(),
        }));
    }
    Ok(Some(current))
}

pub(crate) async fn apply_grade(
    pool: &PgPool,
    input: &GradeAnswerWrite<'_>,
    sources: &[PaperSource],
) -> Result<Option<(ExamAnswerRecord, ExamSession)>, ExamError> {
    let mut tx = pool.begin().await?;
    let Some(current) = lock_finished_session_tx(&mut tx, input.session_id).await? else {
        return Ok(None);
    };
    let existing = find_answer_tx(&mut tx, input.session_id, input.source.question_id).await?;
    let resolved_note =
        validate_grade_input(input.source, existing.as_ref(), input.score, input.note)?;
    let effective_at = monotonic_timestamp(input.at, current.graded_at);
    let graded =
        upsert_graded_answer_tx(&mut tx, input, resolved_note.as_deref(), effective_at).await?;
    let scoring = load_scoring_answers_tx(&mut tx, input.session_id).await?;
    let result = compute_session_result(sources, &scoring);
    let done = result.pending_manual == 0;
    let next_status = if done {
        ExamSessionStatus::Graded
    } else {
        current.status
    };
    let update_sql = format!(
        "UPDATE exam_sessions
         SET raw_score = $2, max_score = $3, status = $4, graded_at = $5, updated_at = NOW()
         WHERE id = $1
         RETURNING {SESSION_COLS}"
    );
    let updated_row: SessionRow = sqlx::query_as(sqlx::AssertSqlSafe(update_sql))
        .bind(input.session_id)
        .bind(result.raw_score)
        .bind(result.max_score)
        .bind(session_status_str(next_status))
        .bind((done.then_some(effective_at)).map(jiff_sqlx::Timestamp::from))
        .fetch_one(&mut *tx)
        .await?;
    if done {
        queue_score_publication_tx(&mut tx, input.session_id).await?;
    }
    tx.commit().await?;
    Ok(Some((graded, updated_row.try_into()?)))
}

#[cfg(test)]
mod tests {
    use jiff::{SignedDuration, Timestamp};
    use serde_json::json;
    use sqlx::PgPool;
    use uuid::Uuid;

    use super::*;
    use crate::modules::exam_grading::repo::publications::mark_sent;
    use crate::modules::questions::{EssayContent, ItemResolution, QuestionContent, QuestionType};

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    async fn seed_package_and_question(
        pool: &PgPool,
        actor_id: Uuid,
        pkg_id: Uuid,
        q_id: Uuid,
    ) -> Result<(), sqlx::Error> {
        sqlx::query(
            "INSERT INTO exam_packages (id, title, subject_id, grade_id, status, created_by_id)
             VALUES ($1, 'Monotonic', $2, $3, 'LOCKED', $4)",
        )
        .bind(pkg_id)
        .bind(Uuid::new_v4())
        .bind(Uuid::new_v4())
        .bind(actor_id)
        .execute(pool)
        .await?;
        sqlx::query(
            "INSERT INTO questions (id, package_id, subject_id, grade_id, author_employee_id, type, created_by_id)
             VALUES ($1, $2, $3, $4, $5, 'ESSAY', $6)",
        )
        .bind(q_id)
        .bind(pkg_id)
        .bind(Uuid::new_v4())
        .bind(Uuid::new_v4())
        .bind(Uuid::new_v4())
        .bind(actor_id)
        .execute(pool)
        .await?;
        Ok(())
    }

    async fn seed_graded_session(
        pool: &PgPool,
        actor_id: Uuid,
        q_id: Uuid,
        t0: Timestamp,
    ) -> Result<Uuid, sqlx::Error> {
        let pkg_id = Uuid::new_v4();
        let sched_id = Uuid::new_v4();
        let session_id = Uuid::new_v4();
        seed_package_and_question(pool, actor_id, pkg_id, q_id).await?;
        sqlx::query(
            "INSERT INTO exam_schedules
             (id, package_id, classroom_id, semester_id, starts_at, ends_at, duration_minutes, type, created_by_id)
             VALUES ($1, $2, $3, $4, $5, $6, 90, 'DAILY', $7)",
        )
        .bind(sched_id)
        .bind(pkg_id)
        .bind(Uuid::new_v4())
        .bind(Uuid::new_v4())
        .bind(jiff_sqlx::Timestamp::from(t0 - SignedDuration::from_hours(2)))
        .bind(jiff_sqlx::Timestamp::from(t0 - SignedDuration::from_hours(1)))
        .bind(actor_id)
        .execute(pool)
        .await?;
        sqlx::query(
            "INSERT INTO exam_sessions
             (id, schedule_id, student_id, user_id, shuffle_seed, started_at, deadline, finalize_at,
              status, submitted_at, raw_score, max_score, graded_at)
             VALUES ($1, $2, $3, $4, 'seed', $5, $6, $6, 'GRADED', $6, 6.0, 10.0, $7)",
        )
        .bind(session_id)
        .bind(sched_id)
        .bind(Uuid::new_v4())
        .bind(Uuid::new_v4())
        .bind(jiff_sqlx::Timestamp::from(
            t0 - SignedDuration::from_hours(2),
        ))
        .bind(jiff_sqlx::Timestamp::from(
            t0 - SignedDuration::from_hours(1),
        ))
        .bind(jiff_sqlx::Timestamp::from(t0))
        .execute(pool)
        .await?;
        Ok(session_id)
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn apply_grade_with_same_timestamp_bumps_graded_at_monotonically_and_defeats_stale_cas(
        pool: PgPool,
    ) -> TestResult {
        let actor_id = Uuid::new_v4();
        let q_id = Uuid::new_v4();
        let t0 = crate::shared::trunc_micros(Timestamp::now());
        let session_id = seed_graded_session(&pool, actor_id, q_id, t0).await?;
        sqlx::query(
            "INSERT INTO exam_answers (session_id, question_id, answer, client_id, score, graded_at)
             VALUES ($1, $2, $3, 'c1', 6.0, $4)",
        )
        .bind(session_id)
        .bind(q_id)
        .bind(json!({ "text": "jawab" }))
        .bind(jiff_sqlx::Timestamp::from(t0))
        .execute(&pool)
        .await?;
        sqlx::query("INSERT INTO score_publications (session_id) VALUES ($1)")
            .bind(session_id)
            .execute(&pool)
            .await?;

        let source = PaperSource {
            question_id: q_id,
            position: Some(1),
            question_type: QuestionType::Essay,
            body_html: "<p>Esai</p>".to_owned(),
            content: QuestionContent::Essay(EssayContent {
                guide_html: Some("<p>Rubrik</p>".to_owned()),
            }),
            points: 10.0,
            resolution: ItemResolution::Normal,
            override_content: None,
        };
        let (_, updated) = apply_grade(
            &pool,
            &GradeAnswerWrite {
                session_id,
                source: &source,
                score: 9.0,
                note: Some("revisi"),
                graded_by_id: actor_id,
                at: t0,
            },
            std::slice::from_ref(&source),
        )
        .await?
        .ok_or("missing session")?;

        assert_eq!(updated.graded_at, Some(t0 + SignedDuration::from_micros(1)));
        let cas_applied = mark_sent(&pool, session_id, t0, Some(t0)).await?;
        assert!(!cas_applied);
        let pub_status: String =
            sqlx::query_scalar("SELECT status FROM score_publications WHERE session_id = $1")
                .bind(session_id)
                .fetch_one(&pool)
                .await?;
        assert_eq!(pub_status, "PENDING");
        Ok(())
    }
}
