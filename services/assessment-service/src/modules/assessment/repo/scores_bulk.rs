use platform_core::error::AppError;
use platform_core::patch::PatchField;
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub(crate) struct BulkUpsertRecord {
    pub enrollment_id: Uuid,
    pub score: Option<f64>,
    pub adjusted_score: PatchField<f64>,
    pub note: PatchField<String>,
}

pub(crate) async fn bulk_upsert_scores_tx(
    pool: &PgPool,
    assessment_item_id: Uuid,
    records: &[BulkUpsertRecord],
    corrected_by_id: Option<Uuid>,
    adjusted_by_id: Option<Uuid>,
) -> Result<i64, AppError> {
    let mut tx = pool.begin().await?;
    for record in records {
        let (adj_mode, adj_val) = patch_f64_parts(&record.adjusted_score);
        let (note_mode, note_val) = patch_str_parts(record.note.clone());
        sqlx::query(
            "INSERT INTO student_scores \
             (enrollment_id, assessment_item_id, score, adjusted_score, adjusted_by_id, adjusted_at, note, corrected_by_id, corrected_at, updated_at) \
             VALUES ($1, $2, $3, \
                 CASE WHEN $4 = 1 THEN $5 ELSE NULL END, \
                 CASE WHEN $4 = 1 THEN $6 ELSE NULL END, \
                 CASE WHEN $4 = 1 THEN NOW() ELSE NULL END, \
                 CASE WHEN $7 = 1 THEN $8 ELSE NULL END, \
                 $9, CASE WHEN $9 IS NOT NULL THEN NOW() ELSE NULL END, NOW()) \
             ON CONFLICT (enrollment_id, assessment_item_id) DO UPDATE SET \
                 score = COALESCE($3, student_scores.score), \
                 adjusted_score = CASE WHEN $4 = 1 THEN $5 WHEN $4 = 2 THEN NULL ELSE student_scores.adjusted_score END, \
                 adjusted_by_id = CASE WHEN $4 = 1 THEN $6 WHEN $4 = 2 THEN NULL ELSE student_scores.adjusted_by_id END, \
                 adjusted_at = CASE WHEN $4 = 1 THEN NOW() WHEN $4 = 2 THEN NULL ELSE student_scores.adjusted_at END, \
                 note = CASE WHEN $7 = 1 THEN $8 WHEN $7 = 2 THEN NULL ELSE student_scores.note END, \
                 corrected_by_id = $9, \
                 corrected_at = CASE WHEN $9 IS NOT NULL THEN NOW() ELSE NULL END, \
                 deleted_at = NULL, \
                 updated_at = NOW()",
        )
        .bind(record.enrollment_id)
        .bind(assessment_item_id)
        .bind(record.score)
        .bind(adj_mode)
        .bind(adj_val)
        .bind(adjusted_by_id)
        .bind(note_mode)
        .bind(note_val)
        .bind(corrected_by_id)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(i64::try_from(records.len()).unwrap_or(i64::MAX))
}

fn patch_f64_parts(field: &PatchField<f64>) -> (i16, Option<f64>) {
    match *field {
        PatchField::Unchanged => (0, None),
        PatchField::Set(v) => (1, Some(v)),
        PatchField::Clear => (2, None),
    }
}

fn patch_str_parts(field: PatchField<String>) -> (i16, Option<String>) {
    match field {
        PatchField::Unchanged => (0, None),
        PatchField::Set(v) => (1, Some(v)),
        PatchField::Clear => (2, None),
    }
}
