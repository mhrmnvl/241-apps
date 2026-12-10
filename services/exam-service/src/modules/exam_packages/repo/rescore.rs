use std::collections::HashMap;

use chrono::{DateTime, Utc};
use serde_json::Value;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_packages::repo::read::load_paper_sources;
use crate::modules::questions::{
    AnswerPayload, ExamAnswerForScoring, ItemResolution, PaperSource, ScoredAnswer,
    compute_session_result,
};

pub(crate) struct ItemKeyAdjustment {
    pub(crate) package_id: Uuid,
    pub(crate) question_id: Uuid,
    pub(crate) resolution: ItemResolution,
    pub(crate) override_content: Option<Value>,
    pub(crate) adjusted_by_id: Uuid,
    pub(crate) adjusted_reason: String,
    pub(crate) adjusted_at: DateTime<Utc>,
}

#[derive(FromRow)]
struct FinishedSessionRow {
    id: Uuid,
    status: String,
    submitted_at: Option<DateTime<Utc>>,
}

#[derive(FromRow)]
struct SessionAnswerRow {
    id: Uuid,
    question_id: Uuid,
    answer: Value,
    score: Option<f64>,
    graded_at: Option<DateTime<Utc>>,
}

async fn load_session_answers(
    tx: &mut Transaction<'_, Postgres>,
    session_id: Uuid,
) -> Result<Vec<ExamAnswerForScoring>, ExamError> {
    let raw: Vec<SessionAnswerRow> = sqlx::query_as(
        "SELECT id, question_id, answer, score, graded_at
         FROM exam_answers WHERE session_id = $1 ORDER BY id ASC",
    )
    .bind(session_id)
    .fetch_all(&mut **tx)
    .await?;
    raw.into_iter()
        .map(|row| {
            let payload: AnswerPayload = serde_json::from_value(row.answer).map_err(|err| {
                ExamError::internal(format!("corrupt exam answer payload: {err}"))
            })?;
            Ok(ExamAnswerForScoring {
                id: row.id,
                question_id: row.question_id,
                answer: payload,
                score: row.score,
                graded_at: row.graded_at,
            })
        })
        .collect()
}

fn next_session_state(
    session: &FinishedSessionRow,
    pending_manual: usize,
    now: DateTime<Utc>,
) -> (&str, Option<DateTime<Utc>>) {
    if pending_manual == 0 {
        ("GRADED", Some(now))
    } else if session.status == "GRADED" {
        let fallback = if session.submitted_at.is_some() {
            "SUBMITTED"
        } else {
            "EXPIRED"
        };
        (fallback, None)
    } else {
        (session.status.as_str(), None)
    }
}

async fn update_session_answer_scores(
    tx: &mut Transaction<'_, Postgres>,
    answers: &[ExamAnswerForScoring],
    scores: &[ScoredAnswer],
) -> Result<(), ExamError> {
    let existing: HashMap<Uuid, Option<f64>> = answers.iter().map(|a| (a.id, a.score)).collect();
    let mut ids = Vec::new();
    let mut next_scores: Vec<Option<f64>> = Vec::new();
    for scored in scores {
        let changed = existing
            .get(&scored.answer_id)
            .is_none_or(|&prev| prev != scored.score);
        if changed {
            ids.push(scored.answer_id);
            next_scores.push(scored.score);
        }
    }
    if ids.is_empty() {
        return Ok(());
    }
    sqlx::query(
        "UPDATE exam_answers a
         SET score = u.score, updated_at = NOW()
         FROM UNNEST($1::uuid[], $2::float8[]) AS u(id, score)
         WHERE a.id = u.id AND a.score IS DISTINCT FROM u.score",
    )
    .bind(&ids)
    .bind(&next_scores)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

async fn rescore_one_session(
    tx: &mut Transaction<'_, Postgres>,
    sources: &[PaperSource],
    session: &FinishedSessionRow,
    now: DateTime<Utc>,
) -> Result<(), ExamError> {
    let answers = load_session_answers(tx, session.id).await?;
    let result = compute_session_result(sources, &answers);
    update_session_answer_scores(tx, &answers, &result.scores).await?;
    let (next_status, next_graded_at) = next_session_state(session, result.pending_manual, now);
    sqlx::query(
        "UPDATE exam_sessions
         SET raw_score = $1, max_score = $2, status = $3, graded_at = $4, updated_at = NOW()
         WHERE id = $5",
    )
    .bind(result.raw_score)
    .bind(result.max_score)
    .bind(next_status)
    .bind(next_graded_at)
    .bind(session.id)
    .execute(&mut **tx)
    .await?;
    sqlx::query(
        "UPDATE score_publications
         SET status = 'PENDING', attempts = 0, permanent_failures = 0,
             last_error = NULL, last_attempt_at = NULL, sent_at = NULL, updated_at = NOW()
         WHERE session_id = $1",
    )
    .bind(session.id)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub(crate) async fn adjust_item_key_and_rescore(
    pool: &PgPool,
    adj: &ItemKeyAdjustment,
) -> Result<usize, ExamError> {
    let mut tx = pool.begin().await?;
    let locked_pkg: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM exam_packages WHERE id = $1 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(adj.package_id)
    .fetch_optional(&mut *tx)
    .await?;
    if locked_pkg.is_none() {
        tx.rollback().await?;
        return Err(ExamError::not_found("Paket soal tidak ditemukan"));
    }
    let updated = sqlx::query(
        "UPDATE exam_package_items
         SET resolution = $1, override_content = $2, adjusted_by_id = $3,
             adjusted_reason = $4, adjusted_at = $5
         WHERE package_id = $6 AND question_id = $7",
    )
    .bind(adj.resolution.as_str())
    .bind(&adj.override_content)
    .bind(adj.adjusted_by_id)
    .bind(&adj.adjusted_reason)
    .bind(adj.adjusted_at)
    .bind(adj.package_id)
    .bind(adj.question_id)
    .execute(&mut *tx)
    .await?;
    if updated.rows_affected() == 0 {
        tx.rollback().await?;
        return Err(ExamError::not_found("Soal tidak ada di paket ini"));
    }
    let sources = load_paper_sources(&mut *tx, adj.package_id).await?;
    let sessions: Vec<FinishedSessionRow> = sqlx::query_as(
        "SELECT s.id, s.status, s.submitted_at
         FROM exam_sessions s
         JOIN exam_schedules sc ON sc.id = s.schedule_id
         WHERE sc.package_id = $1 AND s.status IN ('SUBMITTED', 'EXPIRED', 'GRADED')
         ORDER BY s.id ASC
         FOR UPDATE OF s",
    )
    .bind(adj.package_id)
    .fetch_all(&mut *tx)
    .await?;
    for session in &sessions {
        rescore_one_session(&mut tx, &sources, session, adj.adjusted_at).await?;
    }
    tx.commit().await?;
    Ok(sessions.len())
}

#[cfg(test)]
mod tests {
    use chrono::Duration as ChronoDuration;
    use serde_json::json;
    use sqlx::{PgPool, Row};
    use uuid::Uuid;

    use super::*;
    use crate::modules::exam_packages::domain::{ExamPackageStatus, PackageEdit};
    use crate::modules::exam_packages::repo::mutations::{
        NewExamPackageInput, create_package, soft_delete_unscheduled,
    };
    use crate::modules::exam_packages::repo::questions::add_questions;
    use crate::modules::questions::{
        Choice, ChoiceKey, MultipleChoiceContent, NewQuestionInput, QuestionContent, QuestionType,
        SingleKeyAnswer,
    };

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    fn mc_input(pkg_id: Uuid, subj: Uuid, grade: Uuid, user: Uuid, pts: f64) -> NewQuestionInput {
        NewQuestionInput {
            package_id: pkg_id,
            subject_id: subj,
            grade_id: grade,
            author_employee_id: Uuid::new_v4(),
            question_type: QuestionType::MultipleChoice,
            created_by_id: user,
            body_html: "<p>MC</p>".to_owned(),
            content: QuestionContent::MultipleChoice(MultipleChoiceContent {
                choices: vec![
                    Choice {
                        key: ChoiceKey::A,
                        html: "<p>A</p>".to_owned(),
                    },
                    Choice {
                        key: ChoiceKey::B,
                        html: "<p>B</p>".to_owned(),
                    },
                ],
                answer: SingleKeyAnswer { key: ChoiceKey::B },
            }),
            points: pts,
            copied_from_question_id: None,
            copied_from_version: None,
        }
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn adjust_key_rejects_deleted_package_and_missing_item(pool: PgPool) -> TestResult {
        let user = Uuid::new_v4();
        let subj = Uuid::new_v4();
        let grade = Uuid::new_v4();
        let pkg = create_package(
            &pool,
            &NewExamPackageInput {
                title: "Del Pkg".to_owned(),
                subject_id: subj,
                grade_id: grade,
                created_by_id: user,
            },
        )
        .await?;
        let draft = PackageEdit {
            expected: ExamPackageStatus::Draft,
            next: ExamPackageStatus::Draft,
        };
        let added = add_questions(
            &pool,
            pkg.package.id,
            draft,
            &[mc_input(pkg.package.id, subj, grade, user, 2.0)],
        )
        .await?
        .ok_or("added")?;
        let qid = added.items[0].question_id;

        let missing_item = adjust_item_key_and_rescore(
            &pool,
            &ItemKeyAdjustment {
                package_id: pkg.package.id,
                question_id: Uuid::new_v4(),
                resolution: ItemResolution::BonusAll,
                override_content: None,
                adjusted_by_id: user,
                adjusted_reason: "Soal tidak ada".to_owned(),
                adjusted_at: Utc::now(),
            },
        )
        .await;
        assert_eq!(
            missing_item.err().map(|e| e.status_code()),
            Some(axum::http::StatusCode::NOT_FOUND)
        );

        assert!(soft_delete_unscheduled(&pool, pkg.package.id).await?);
        let deleted_pkg = adjust_item_key_and_rescore(
            &pool,
            &ItemKeyAdjustment {
                package_id: pkg.package.id,
                question_id: qid,
                resolution: ItemResolution::BonusAll,
                override_content: None,
                adjusted_by_id: user,
                adjusted_reason: "Paket sudah dihapus".to_owned(),
                adjusted_at: Utc::now(),
            },
        )
        .await;
        assert_eq!(
            deleted_pkg.err().map(|e| e.status_code()),
            Some(axum::http::StatusCode::NOT_FOUND)
        );
        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn adjust_key_skips_unchanged_answer_rows_when_batching(pool: PgPool) -> TestResult {
        let user = Uuid::new_v4();
        let subj = Uuid::new_v4();
        let grade = Uuid::new_v4();
        let pkg = create_package(
            &pool,
            &NewExamPackageInput {
                title: "Batch Pkg".to_owned(),
                subject_id: subj,
                grade_id: grade,
                created_by_id: user,
            },
        )
        .await?;
        let draft = PackageEdit {
            expected: ExamPackageStatus::Draft,
            next: ExamPackageStatus::Draft,
        };
        let added = add_questions(
            &pool,
            pkg.package.id,
            draft,
            &[
                mc_input(pkg.package.id, subj, grade, user, 2.0),
                mc_input(pkg.package.id, subj, grade, user, 3.0),
            ],
        )
        .await?
        .ok_or("added")?;
        let q1 = added.items[0].question_id;
        let q2 = added.items[1].question_id;
        let sched = Uuid::new_v4();
        let sid = Uuid::new_v4();
        let now = Utc::now();
        let old_ts = now - ChronoDuration::hours(2);
        sqlx::query(
            "INSERT INTO exam_schedules (id, package_id, classroom_id, semester_id, starts_at, ends_at, duration_minutes, created_by_id)
             VALUES ($1, $2, $3, $4, $5, $6, 60, $7)",
        )
        .bind(sched)
        .bind(pkg.package.id)
        .bind(Uuid::new_v4())
        .bind(Uuid::new_v4())
        .bind(old_ts)
        .bind(now + ChronoDuration::hours(1))
        .bind(user)
        .execute(&pool)
        .await?;
        sqlx::query(
            "INSERT INTO exam_sessions (id, schedule_id, student_id, user_id, shuffle_seed, started_at, deadline, finalize_at, status, submitted_at, raw_score, max_score)
             VALUES ($1, $2, $3, $4, 's1', $5, $6, $7, 'GRADED', $6, 3.0, 5.0)",
        )
        .bind(sid)
        .bind(sched)
        .bind(Uuid::new_v4())
        .bind(Uuid::new_v4())
        .bind(old_ts)
        .bind(now)
        .bind(now)
        .execute(&pool)
        .await?;
        let a1 = Uuid::new_v4();
        let a2 = Uuid::new_v4();
        sqlx::query(
            "INSERT INTO exam_answers (id, session_id, question_id, answer, client_id, score, updated_at)
             VALUES ($1, $2, $3, $4, 'c1', 0.0, $8), ($5, $2, $6, $7, 'c2', 3.0, $8)",
        )
        .bind(a1)
        .bind(sid)
        .bind(q1)
        .bind(json!({ "key": "A" }))
        .bind(a2)
        .bind(q2)
        .bind(json!({ "key": "B" }))
        .bind(old_ts)
        .execute(&pool)
        .await?;

        let a2_before: DateTime<Utc> =
            sqlx::query_scalar("SELECT updated_at FROM exam_answers WHERE id = $1")
                .bind(a2)
                .fetch_one(&pool)
                .await?;

        adjust_item_key_and_rescore(
            &pool,
            &ItemKeyAdjustment {
                package_id: pkg.package.id,
                question_id: q1,
                resolution: ItemResolution::BonusAll,
                override_content: None,
                adjusted_by_id: user,
                adjusted_reason: "Bonus soal 1".to_owned(),
                adjusted_at: now,
            },
        )
        .await?;

        let row1 = sqlx::query("SELECT score, updated_at FROM exam_answers WHERE id = $1")
            .bind(a1)
            .fetch_one(&pool)
            .await?;
        let row2 = sqlx::query("SELECT score, updated_at FROM exam_answers WHERE id = $1")
            .bind(a2)
            .fetch_one(&pool)
            .await?;
        assert_eq!(row1.get::<Option<f64>, _>("score"), Some(2.0));
        assert!(row1.get::<DateTime<Utc>, _>("updated_at") > a2_before);
        assert_eq!(row2.get::<Option<f64>, _>("score"), Some(3.0));
        assert_eq!(row2.get::<DateTime<Utc>, _>("updated_at"), a2_before);
        Ok(())
    }
}
