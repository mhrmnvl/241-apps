use super::{CLASS, ID, ITEM, PUSH, SUBMISSION, TERM, WEIGHT, attempt, leave_pending, setup};
use crate::common::{TestResult, send_json};
use axum::http::{Method, StatusCode};
use serde_json::json;
use service_kit::error::AppError;
use sqlx::PgPool;
use std::time::Duration;

pub(super) async fn assert_closed(pool: &PgPool) -> TestResult {
    for sql in [ITEM, WEIGHT, PUSH, SUBMISSION] {
        let write = sqlx::query(sqlx::AssertSqlSafe(sql))
            .bind(ID)
            .execute(pool)
            .await;
        let Err(error) = write else {
            return Err(format!("accepted {sql}").into());
        };
        let error = AppError::from(error);
        assert_eq!(error.status_code(), StatusCode::CONFLICT);
        assert_eq!(error.into_refusal().code, "ASSIGNMENT_CLOSED");
    }
    Ok(())
}

#[sqlx::test]
async fn a_writer_already_in_a_transaction_cannot_add_grades_after_closing(
    pool: PgPool,
) -> TestResult {
    let f = setup(&pool).await?;
    let mut writer = pool.begin().await?;
    sqlx::query("SELECT 1").execute(&mut *writer).await?;
    leave_pending(&f).await?;
    let write = sqlx::query(ITEM).bind(ID).execute(&mut *writer).await;
    let Err(error) = write else {
        return Err("late item accepted".into());
    };
    assert_eq!(
        AppError::from(error).into_refusal().code,
        "ASSIGNMENT_CLOSED"
    );
    writer.rollback().await?;
    assert_closed(&pool).await
}

#[sqlx::test]
async fn a_class_writer_that_wins_forces_a_fresh_history_check(pool: PgPool) -> TestResult {
    let f = setup(&pool).await?;
    let mut writer = pool.begin().await?;
    let pid: i32 = sqlx::query_scalar(
        "SELECT pg_backend_pid() FROM pg_advisory_xact_lock(hashtextextended($1,0))",
    )
    .bind(format!("score-class:{CLASS}:{TERM}"))
    .fetch_one(&mut *writer)
    .await?;
    let commit = async {
        loop {
            let waiting: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM pg_locks WHERE NOT granted AND locktype='advisory' AND $1=ANY(pg_blocking_pids(pid)))")
                .bind(pid).fetch_one(&mut *writer).await?;
            if waiting {
                break;
            }
            tokio::task::yield_now().await;
        }
        sqlx::query(SUBMISSION)
            .bind(ID)
            .execute(&mut *writer)
            .await?;
        writer.commit().await
    };
    let (reply, result) = tokio::time::timeout(Duration::from_secs(8), async {
        tokio::join!(attempt(&f, "staff", StatusCode::CONFLICT), commit)
    })
    .await?;
    result?;
    assert_eq!(reply?["code"], "ASSIGNMENT_NOT_EMPTY");
    Ok(())
}

#[sqlx::test]
async fn pending_removal_blocks_publication_with_recovery_instructions(pool: PgPool) -> TestResult {
    let f = setup(&pool).await?;
    leave_pending(&f).await?;
    let (status, body) = send_json(
        &f.app,
        Method::POST,
        "/student-report-cards/publish/bulk",
        Some("staff"),
        None,
        Some(json!({"classroomId":CLASS,"semesterId":TERM})),
    )
    .await?;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(body["code"], "CLASS_REMOVAL_PENDING");
    Ok(())
}
