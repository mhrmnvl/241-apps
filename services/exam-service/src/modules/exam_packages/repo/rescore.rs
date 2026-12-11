use jiff::Timestamp;
use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_packages::repo::read::load_paper_sources;
use crate::modules::questions::ItemResolution;

use super::rescore_session::{FinishedSessionRow, rescore_one_session};

pub(crate) struct ItemKeyAdjustment {
    pub(crate) package_id: Uuid,
    pub(crate) question_id: Uuid,
    pub(crate) resolution: ItemResolution,
    pub(crate) override_content: Option<Value>,
    pub(crate) adjusted_by_id: Uuid,
    pub(crate) adjusted_reason: String,
    pub(crate) adjusted_at: Timestamp,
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
    .bind(jiff_sqlx::Timestamp::from(adj.adjusted_at))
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
        "SELECT s.id, s.status, s.submitted_at, s.graded_at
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
    use jiff::SignedDuration;
    use serde_json::json;
    use sqlx::{PgPool, Row};
    use uuid::Uuid;

    use super::*;
    use crate::modules::exam_grading::test_support::mark_sent;
    use crate::modules::exam_packages::domain::{ExamPackageStatus, PackageEdit};
    use crate::modules::exam_packages::repo::mutations::{
        NewExamPackageInput, create_package, soft_delete_unscheduled,
    };
    use crate::modules::exam_packages::repo::questions::add_questions;
    use crate::modules::questions::{
        Choice, ChoiceKey, MultipleChoiceContent, NewQuestionInput, QuestionContent, QuestionType,
        ShortAnswerAnswer, ShortAnswerContent, SingleKeyAnswer,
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
                adjusted_at: Timestamp::now(),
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
                adjusted_at: Timestamp::now(),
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
        let now = Timestamp::now();
        let old_ts = now - SignedDuration::from_hours(2);
        sqlx::query(
            "INSERT INTO exam_schedules (id, package_id, classroom_id, semester_id, starts_at, ends_at, duration_minutes, created_by_id)
             VALUES ($1, $2, $3, $4, $5, $6, 60, $7)",
        )
        .bind(sched)
        .bind(pkg.package.id)
        .bind(Uuid::new_v4())
        .bind(Uuid::new_v4())
        .bind(jiff_sqlx::Timestamp::from(old_ts))
        .bind(jiff_sqlx::Timestamp::from(now + SignedDuration::from_hours(1)))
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
        .bind(jiff_sqlx::Timestamp::from(old_ts))
        .bind(jiff_sqlx::Timestamp::from(now))
        .bind(jiff_sqlx::Timestamp::from(now))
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
        .bind(jiff_sqlx::Timestamp::from(old_ts))
        .execute(&pool)
        .await?;

        let a2_before: Timestamp = sqlx::query_scalar::<_, jiff_sqlx::Timestamp>(
            "SELECT updated_at FROM exam_answers WHERE id = $1",
        )
        .bind(a2)
        .fetch_one(&pool)
        .await?
        .to_jiff();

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
        assert!(row1.get::<jiff_sqlx::Timestamp, _>("updated_at").to_jiff() > a2_before);
        assert_eq!(row2.get::<Option<f64>, _>("score"), Some(3.0));
        assert_eq!(
            row2.get::<jiff_sqlx::Timestamp, _>("updated_at").to_jiff(),
            a2_before
        );
        Ok(())
    }

    fn short_answer_input(
        pkg_id: Uuid,
        subj: Uuid,
        grade: Uuid,
        user: Uuid,
        pts: f64,
    ) -> NewQuestionInput {
        NewQuestionInput {
            package_id: pkg_id,
            subject_id: subj,
            grade_id: grade,
            author_employee_id: Uuid::new_v4(),
            question_type: QuestionType::ShortAnswer,
            created_by_id: user,
            body_html: "<p>SA</p>".to_owned(),
            content: QuestionContent::ShortAnswer(ShortAnswerContent {
                answer: ShortAnswerAnswer {
                    accepted: vec!["jakarta".to_owned()],
                    ignore_case: true,
                    ignore_harakat: false,
                },
            }),
            points: pts,
            copied_from_question_id: None,
            copied_from_version: None,
        }
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn adjust_key_inserts_pending_publication_when_submitted_becomes_graded(
        pool: PgPool,
    ) -> TestResult {
        let user = Uuid::new_v4();
        let subj = Uuid::new_v4();
        let grade = Uuid::new_v4();
        let pkg = create_package(
            &pool,
            &NewExamPackageInput {
                title: "Sub To Graded".to_owned(),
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
            &[short_answer_input(pkg.package.id, subj, grade, user, 5.0)],
        )
        .await?
        .ok_or("added")?;
        let q_sa = added.items[0].question_id;
        let sched = Uuid::new_v4();
        let sub_sid = Uuid::new_v4();
        let empty_exp_sid = Uuid::new_v4();
        let now = crate::shared::trunc_micros(Timestamp::now());
        sqlx::query(
            "INSERT INTO exam_schedules (id, package_id, classroom_id, semester_id, starts_at, ends_at, duration_minutes, created_by_id)
             VALUES ($1, $2, $3, $4, $5, $6, 60, $7)",
        )
        .bind(sched)
        .bind(pkg.package.id)
        .bind(Uuid::new_v4())
        .bind(Uuid::new_v4())
        .bind(jiff_sqlx::Timestamp::from(now - SignedDuration::from_hours(2)))
        .bind(jiff_sqlx::Timestamp::from(now + SignedDuration::from_hours(1)))
        .bind(user)
        .execute(&pool)
        .await?;
        sqlx::query(
            "INSERT INTO exam_sessions
             (id, schedule_id, student_id, user_id, shuffle_seed, started_at, deadline, finalize_at,
              status, submitted_at, raw_score, max_score, graded_at)
             VALUES ($1, $2, $3, $4, 's1', $5, $6, $6, 'SUBMITTED', $6, 0.0, 5.0, NULL),
                    ($7, $2, $8, $9, 's2', $5, $6, $6, 'EXPIRED', NULL, 0.0, 5.0, NULL)",
        )
        .bind(sub_sid)
        .bind(sched)
        .bind(Uuid::new_v4())
        .bind(Uuid::new_v4())
        .bind(jiff_sqlx::Timestamp::from(
            now - SignedDuration::from_hours(1),
        ))
        .bind(jiff_sqlx::Timestamp::from(now))
        .bind(empty_exp_sid)
        .bind(Uuid::new_v4())
        .bind(Uuid::new_v4())
        .execute(&pool)
        .await?;
        sqlx::query(
            "INSERT INTO exam_answers (id, session_id, question_id, answer, client_id, score)
             VALUES ($1, $2, $3, $4, 'c-sa', NULL)",
        )
        .bind(Uuid::new_v4())
        .bind(sub_sid)
        .bind(q_sa)
        .bind(json!({ "text": "bandung" }))
        .execute(&pool)
        .await?;

        adjust_item_key_and_rescore(
            &pool,
            &ItemKeyAdjustment {
                package_id: pkg.package.id,
                question_id: q_sa,
                resolution: ItemResolution::BonusAll,
                override_content: None,
                adjusted_by_id: user,
                adjusted_reason: "Bonus isian singkat".to_owned(),
                adjusted_at: now,
            },
        )
        .await?;

        let sub_status: String =
            sqlx::query_scalar("SELECT status FROM exam_sessions WHERE id = $1")
                .bind(sub_sid)
                .fetch_one(&pool)
                .await?;
        assert_eq!(sub_status, "GRADED");

        let pub_row = sqlx::query(
            "SELECT status, attempts, permanent_failures, sent_at
             FROM score_publications WHERE session_id = $1",
        )
        .bind(sub_sid)
        .fetch_optional(&pool)
        .await?
        .ok_or("expected inserted score_publications row")?;
        assert_eq!(pub_row.get::<String, _>("status"), "PENDING");
        assert_eq!(pub_row.get::<i32, _>("attempts"), 0);
        assert_eq!(pub_row.get::<i32, _>("permanent_failures"), 0);
        assert!(
            pub_row
                .get::<Option<jiff_sqlx::Timestamp>, _>("sent_at")
                .is_none()
        );

        let empty_pub_count: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM score_publications WHERE session_id = $1")
                .bind(empty_exp_sid)
                .fetch_one(&pool)
                .await?;
        assert_eq!(empty_pub_count, 0);
        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn adjust_key_rescore_bumps_graded_at_monotonically_and_defeats_stale_cas(
        pool: PgPool,
    ) -> TestResult {
        let user = Uuid::new_v4();
        let subj = Uuid::new_v4();
        let grade = Uuid::new_v4();
        let pkg = create_package(
            &pool,
            &NewExamPackageInput {
                title: "Monotonic Rescore".to_owned(),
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
            &[mc_input(pkg.package.id, subj, grade, user, 4.0)],
        )
        .await?
        .ok_or("added")?;
        let q1 = added.items[0].question_id;
        let sched = Uuid::new_v4();
        let sid = Uuid::new_v4();
        let t0 = crate::shared::trunc_micros(Timestamp::now());
        sqlx::query(
            "INSERT INTO exam_schedules (id, package_id, classroom_id, semester_id, starts_at, ends_at, duration_minutes, created_by_id)
             VALUES ($1, $2, $3, $4, $5, $6, 60, $7)",
        )
        .bind(sched)
        .bind(pkg.package.id)
        .bind(Uuid::new_v4())
        .bind(Uuid::new_v4())
        .bind(jiff_sqlx::Timestamp::from(t0 - SignedDuration::from_hours(2)))
        .bind(jiff_sqlx::Timestamp::from(t0 + SignedDuration::from_hours(1)))
        .bind(user)
        .execute(&pool)
        .await?;
        sqlx::query(
            "INSERT INTO exam_sessions
             (id, schedule_id, student_id, user_id, shuffle_seed, started_at, deadline, finalize_at,
              status, submitted_at, raw_score, max_score, graded_at)
             VALUES ($1, $2, $3, $4, 's1', $5, $6, $6, 'GRADED', $6, 0.0, 4.0, $6)",
        )
        .bind(sid)
        .bind(sched)
        .bind(Uuid::new_v4())
        .bind(Uuid::new_v4())
        .bind(jiff_sqlx::Timestamp::from(
            t0 - SignedDuration::from_hours(1),
        ))
        .bind(jiff_sqlx::Timestamp::from(t0))
        .execute(&pool)
        .await?;
        sqlx::query(
            "INSERT INTO exam_answers (id, session_id, question_id, answer, client_id, score)
             VALUES ($1, $2, $3, $4, 'c1', 0.0)",
        )
        .bind(Uuid::new_v4())
        .bind(sid)
        .bind(q1)
        .bind(json!({ "key": "A" }))
        .execute(&pool)
        .await?;
        sqlx::query("INSERT INTO score_publications (session_id) VALUES ($1)")
            .bind(sid)
            .execute(&pool)
            .await?;

        adjust_item_key_and_rescore(
            &pool,
            &ItemKeyAdjustment {
                package_id: pkg.package.id,
                question_id: q1,
                resolution: ItemResolution::BonusAll,
                override_content: None,
                adjusted_by_id: user,
                adjusted_reason: "Bonus soal MC".to_owned(),
                adjusted_at: t0,
            },
        )
        .await?;

        let next_graded_at: Option<Timestamp> =
            sqlx::query_scalar::<_, Option<jiff_sqlx::Timestamp>>(
                "SELECT graded_at FROM exam_sessions WHERE id = $1",
            )
            .bind(sid)
            .fetch_one(&pool)
            .await?
            .map(jiff_sqlx::Timestamp::to_jiff);
        assert_eq!(next_graded_at, Some(t0 + SignedDuration::from_micros(1)));

        let cas_applied = mark_sent(&pool, sid, t0, Some(t0)).await?;
        assert!(!cas_applied);
        let pub_status: String =
            sqlx::query_scalar("SELECT status FROM score_publications WHERE session_id = $1")
                .bind(sid)
                .fetch_one(&pool)
                .await?;
        assert_eq!(pub_status, "PENDING");
        Ok(())
    }
}
