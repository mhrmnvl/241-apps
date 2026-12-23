use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::exam_packages::domain::{ExamPackageDetail, PackageEdit};
use crate::modules::exam_packages::repo::{fetch_detail_in_tx, lock_and_claim};

pub(crate) const POSITION_SHIFT: i32 = 1_000_000;

pub(crate) async fn reorder_questions(
    pool: &PgPool,
    package_id: Uuid,
    edit: PackageEdit,
    question_ids: &[Uuid],
) -> Result<Option<ExamPackageDetail>, AppError> {
    let mut tx = pool.begin().await?;
    if !lock_and_claim(&mut tx, package_id, edit).await? {
        tx.rollback().await?;
        return Ok(None);
    }
    let total: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM exam_package_items WHERE package_id = $1")
            .bind(package_id)
            .fetch_one(&mut *tx)
            .await?;
    if usize::try_from(total).ok() != Some(question_ids.len()) {
        tx.rollback().await?;
        return Ok(None);
    }
    sqlx::query("UPDATE exam_package_items SET position = position + $2 WHERE package_id = $1")
        .bind(package_id)
        .bind(POSITION_SHIFT)
        .execute(&mut *tx)
        .await?;
    let mut placed: u64 = 0;
    for (idx, qid) in question_ids.iter().enumerate() {
        let pos = i32::try_from(idx + 1)
            .map_err(|_| AppError::bad_request("TOO_MANY_PACKAGE_QUESTIONS"))?;
        let res = sqlx::query(
            "UPDATE exam_package_items
             SET position = $3
             WHERE package_id = $1 AND question_id = $2 AND position > $4",
        )
        .bind(package_id)
        .bind(qid)
        .bind(pos)
        .bind(POSITION_SHIFT)
        .execute(&mut *tx)
        .await?;
        placed += res.rows_affected();
    }
    if u64::try_from(total).ok() != Some(placed) {
        tx.rollback().await?;
        return Ok(None);
    }
    let detail = fetch_detail_in_tx(&mut tx, package_id).await?;
    tx.commit().await?;
    Ok(Some(detail))
}
