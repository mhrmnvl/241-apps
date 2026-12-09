use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

async fn has_live_references(
    tx: &mut Transaction<'_, Postgres>,
    attachment_id: Uuid,
) -> Result<bool, AppError> {
    let needle = attachment_id.to_string().to_lowercase();
    let referenced: bool = sqlx::query_scalar(
        "SELECT (
            EXISTS (
                SELECT 1 FROM incident_evidences ie
                JOIN student_incidents si ON si.id = ie.incident_id
                WHERE ie.attachment_id = $1 AND si.deleted_at IS NULL
            )
            OR EXISTS (
                SELECT 1 FROM counseling_letter_attachments la
                JOIN counseling_letters cl ON cl.id = la.letter_id
                WHERE la.attachment_id = $1 AND cl.deleted_at IS NULL
            )
            OR EXISTS (
                SELECT 1 FROM counseling_letters
                WHERE signed_archive_attachment_id = $1 AND deleted_at IS NULL
            )
            OR EXISTS (
                SELECT 1 FROM counseling_letter_settings
                WHERE logo_attachment_id = $1 OR stamp_attachment_id = $1
            )
            OR EXISTS (
                SELECT 1 FROM counseling_signers
                WHERE signature_attachment_id = $1 AND deleted_at IS NULL
            )
            OR EXISTS (
                SELECT 1 FROM activity_documents ad
                JOIN student_activities sa ON sa.id = ad.activity_id
                WHERE ad.attachment_id = $1 AND sa.deleted_at IS NULL
            )
            OR EXISTS (
                SELECT 1 FROM counseling_letters
                WHERE deleted_at IS NULL
                  AND status IN ('ISSUED', 'SIGNED_ARCHIVED', 'VOID')
                  AND (
                    POSITION($2 IN LOWER(COALESCE(letterhead_snapshot::text, ''))) > 0
                    OR POSITION($2 IN LOWER(COALESCE(signers_snapshot::text, ''))) > 0
                  )
            )
        )",
    )
    .bind(attachment_id)
    .bind(needle)
    .fetch_one(&mut **tx)
    .await?;
    Ok(referenced)
}

pub(in crate::modules::attachments) async fn try_soft_delete_unreferenced(
    pool: &PgPool,
    attachment_id: Uuid,
) -> Result<Option<String>, AppError> {
    let mut tx = pool.begin().await?;
    let storage_key: Option<String> = sqlx::query_scalar(
        "SELECT storage_key FROM counseling_attachments WHERE id = $1 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(attachment_id)
    .fetch_optional(&mut *tx)
    .await?;

    let Some(storage_key) = storage_key else {
        return Ok(None);
    };
    if has_live_references(&mut tx, attachment_id).await? {
        return Ok(None);
    }

    sqlx::query("UPDATE counseling_attachments SET deleted_at = now() WHERE id = $1")
        .bind(attachment_id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(Some(storage_key))
}

pub(crate) async fn lock_active_attachment_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    attachment_id: Uuid,
) -> Result<(), AppError> {
    let found: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM counseling_attachments WHERE id = $1 AND deleted_at IS NULL FOR SHARE",
    )
    .bind(attachment_id)
    .fetch_optional(&mut **tx)
    .await?;
    if found.is_none() {
        return Err(AppError::not_found("Lampiran tidak ditemukan"));
    }
    Ok(())
}
