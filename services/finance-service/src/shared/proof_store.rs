use platform_core::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

pub(crate) struct NewProofFile {
    pub id: Uuid,
    pub original_name: String,
    pub mime_type: String,
    pub size_bytes: i32,
    pub storage_key: String,
    pub uploaded_by_id: Uuid,
}

pub(crate) async fn insert_proof_file_tx(
    tx: &mut Transaction<'_, Postgres>,
    proof: &NewProofFile,
) -> Result<(), AppError> {
    sqlx::query(
        "INSERT INTO finance_proof_files \
         (id, original_name, mime_type, size_bytes, storage_key, uploaded_by_id) \
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(proof.id)
    .bind(&proof.original_name)
    .bind(&proof.mime_type)
    .bind(proof.size_bytes)
    .bind(&proof.storage_key)
    .bind(proof.uploaded_by_id)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub(crate) async fn delete_unreferenced_proof_tx(
    tx: &mut Transaction<'_, Postgres>,
    proof_id: Uuid,
    storage_key: String,
) -> Result<Option<String>, AppError> {
    let locked: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM finance_proof_files WHERE id = $1 FOR UPDATE")
            .bind(proof_id)
            .fetch_optional(&mut **tx)
            .await?;
    if locked.is_none() {
        return Ok(None);
    }
    let ref_count: i64 = sqlx::query_scalar(
        "SELECT (\
            (SELECT COUNT(*) FROM cash_transactions WHERE proof_file_id = $1) \
            + (SELECT COUNT(*) FROM student_payments WHERE proof_file_id = $1) \
            + (SELECT COUNT(*) FROM transfer_confirmations WHERE proof_file_id = $1)\
         )::BIGINT",
    )
    .bind(proof_id)
    .fetch_one(&mut **tx)
    .await?;
    if ref_count == 0 {
        sqlx::query("DELETE FROM finance_proof_files WHERE id = $1")
            .bind(proof_id)
            .execute(&mut **tx)
            .await?;
        return Ok(Some(storage_key));
    }
    Ok(None)
}
