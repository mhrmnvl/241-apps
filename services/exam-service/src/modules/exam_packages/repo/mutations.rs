use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::exam_packages::domain::{
    ExamPackageDetail, ExamPackageStatus, PackageEdit, PackageQuestionNote, PackageReviewAction,
};
use crate::modules::exam_packages::repo::{
    PackageRow, fetch_detail_in_tx, insert_questions_in_tx, lock_and_claim, map_package,
};
use crate::modules::questions::NewQuestionInput;

pub(crate) struct NewExamPackageInput {
    pub(crate) title: String,
    pub(crate) subject_id: Uuid,
    pub(crate) grade_id: Uuid,
    pub(crate) created_by_id: Uuid,
}

pub(crate) struct NewReviewInput {
    pub(crate) action: PackageReviewAction,
    pub(crate) by_user_id: Uuid,
    pub(crate) note: Option<String>,
    pub(crate) question_notes: Vec<PackageQuestionNote>,
}

pub(crate) async fn create_package(
    pool: &PgPool,
    input: &NewExamPackageInput,
) -> Result<ExamPackageDetail, AppError> {
    let row: PackageRow = sqlx::query_as(
        "INSERT INTO exam_packages (title, subject_id, grade_id, created_by_id)
         VALUES ($1, $2, $3, $4)
         RETURNING id, title, subject_id, grade_id, status, locked_at,
                   created_by_id, created_at, updated_at, deleted_at",
    )
    .bind(&input.title)
    .bind(input.subject_id)
    .bind(input.grade_id)
    .bind(input.created_by_id)
    .fetch_one(pool)
    .await?;
    Ok(ExamPackageDetail {
        package: map_package(row)?,
        items: Vec::new(),
    })
}

pub(crate) async fn create_with_questions(
    pool: &PgPool,
    input: &NewExamPackageInput,
    questions: &[NewQuestionInput],
) -> Result<ExamPackageDetail, AppError> {
    let mut tx = pool.begin().await?;
    let package_id: Uuid = sqlx::query_scalar(
        "INSERT INTO exam_packages (title, subject_id, grade_id, created_by_id)
         VALUES ($1, $2, $3, $4)
         RETURNING id",
    )
    .bind(&input.title)
    .bind(input.subject_id)
    .bind(input.grade_id)
    .bind(input.created_by_id)
    .fetch_one(&mut *tx)
    .await?;
    insert_questions_in_tx(&mut tx, package_id, questions).await?;
    let detail = fetch_detail_in_tx(&mut tx, package_id).await?;
    tx.commit().await?;
    Ok(detail)
}

pub(crate) async fn rename_package(
    pool: &PgPool,
    id: Uuid,
    edit: PackageEdit,
    title: &str,
) -> Result<Option<ExamPackageDetail>, AppError> {
    let mut tx = pool.begin().await?;
    if !lock_and_claim(&mut tx, id, edit).await? {
        tx.rollback().await?;
        return Ok(None);
    }
    sqlx::query("UPDATE exam_packages SET title = $2, updated_at = NOW() WHERE id = $1")
        .bind(id)
        .bind(title)
        .execute(&mut *tx)
        .await?;
    let detail = fetch_detail_in_tx(&mut tx, id).await?;
    tx.commit().await?;
    Ok(Some(detail))
}

pub(crate) async fn soft_delete_unscheduled(pool: &PgPool, id: Uuid) -> Result<bool, AppError> {
    let result = sqlx::query(
        "UPDATE exam_packages
         SET deleted_at = NOW(), updated_at = NOW()
         WHERE id = $1
           AND status IN ('DRAFT', 'RETURNED', 'APPROVED')
           AND deleted_at IS NULL",
    )
    .bind(id)
    .execute(pool)
    .await?;
    Ok(result.rows_affected() > 0)
}

async fn record_status_and_review(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    to: ExamPackageStatus,
    review: &NewReviewInput,
) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE exam_packages
         SET status = $2,
             locked_at = CASE WHEN $2 = 'LOCKED' THEN NOW() ELSE locked_at END,
             updated_at = NOW()
         WHERE id = $1",
    )
    .bind(id)
    .bind(to.as_str())
    .execute(&mut **tx)
    .await?;
    let notes_json = serde_json::to_value(&review.question_notes)
        .map_err(|err| AppError::internal(format!("serialize review notes: {err}")))?;
    sqlx::query(
        "INSERT INTO exam_package_reviews (package_id, action, by_user_id, note, question_notes)
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(id)
    .bind(review.action.as_str())
    .bind(review.by_user_id)
    .bind(&review.note)
    .bind(&notes_json)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub(crate) async fn transition_status(
    pool: &PgPool,
    id: Uuid,
    from_statuses: &[ExamPackageStatus],
    to: ExamPackageStatus,
    review: &NewReviewInput,
) -> Result<bool, AppError> {
    let mut tx = pool.begin().await?;
    let current: Option<String> = sqlx::query_scalar(
        "SELECT status FROM exam_packages WHERE id = $1 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    let matches_from = current
        .as_deref()
        .is_some_and(|s| from_statuses.iter().any(|f| f.as_str() == s));
    if !matches_from {
        tx.rollback().await?;
        return Ok(false);
    }
    if review.action == PackageReviewAction::Submit {
        let count: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM exam_package_items WHERE package_id = $1")
                .bind(id)
                .fetch_one(&mut *tx)
                .await?;
        if count == 0 {
            tx.rollback().await?;
            return Ok(false);
        }
    }
    record_status_and_review(&mut tx, id, to, review).await?;
    tx.commit().await?;
    Ok(true)
}
