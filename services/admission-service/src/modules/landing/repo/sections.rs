use platform_core::error::AppError;
use serde_json::Value;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::landing::domain::{LandingSectionKey, LandingSectionRecord};

#[derive(Debug, FromRow)]
struct LandingSectionDbRow {
    key: String,
    published: Option<Value>,
    draft: Option<Value>,
    published_at: Option<jiff_sqlx::Timestamp>,
    published_by_id: Option<Uuid>,
    draft_updated_at: Option<jiff_sqlx::Timestamp>,
    draft_updated_by_id: Option<Uuid>,
}

impl From<LandingSectionDbRow> for LandingSectionRecord {
    fn from(row: LandingSectionDbRow) -> Self {
        Self {
            key: row.key,
            published: row.published,
            draft: row.draft,
            published_at: row.published_at.map(jiff_sqlx::Timestamp::to_jiff),
            published_by_id: row.published_by_id,
            draft_updated_at: row.draft_updated_at.map(jiff_sqlx::Timestamp::to_jiff),
            draft_updated_by_id: row.draft_updated_by_id,
        }
    }
}

pub(in crate::modules::landing) async fn find_all_sections(
    pool: &PgPool,
) -> Result<Vec<LandingSectionRecord>, AppError> {
    let rows: Vec<LandingSectionDbRow> = sqlx::query_as(
        "SELECT key, published, draft, published_at, published_by_id, draft_updated_at, draft_updated_by_id \
         FROM admission_landing_sections",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(LandingSectionRecord::from).collect())
}

pub(in crate::modules::landing) async fn save_draft(
    pool: &PgPool,
    key: LandingSectionKey,
    document: &Value,
    user_id: Uuid,
) -> Result<(), AppError> {
    sqlx::query(
        "INSERT INTO admission_landing_sections (key, draft, draft_updated_at, draft_updated_by_id) \
         VALUES ($1, $2, now(), $3) \
         ON CONFLICT (key) DO UPDATE \
         SET draft = EXCLUDED.draft, draft_updated_at = now(), draft_updated_by_id = EXCLUDED.draft_updated_by_id",
    )
    .bind(key.as_str())
    .bind(document)
    .bind(user_id)
    .execute(pool)
    .await?;
    Ok(())
}

pub(in crate::modules::landing) async fn publish_all(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<u64, AppError> {
    let res = sqlx::query(
        "UPDATE admission_landing_sections \
         SET published = draft, draft = NULL, published_at = now(), published_by_id = $1 \
         WHERE draft IS NOT NULL",
    )
    .bind(user_id)
    .execute(pool)
    .await?;
    Ok(res.rows_affected())
}

pub(in crate::modules::landing) async fn discard_all(pool: &PgPool) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE admission_landing_sections \
         SET draft = NULL, draft_updated_at = NULL, draft_updated_by_id = NULL \
         WHERE draft IS NOT NULL OR draft_updated_at IS NOT NULL OR draft_updated_by_id IS NOT NULL",
    )
    .execute(pool)
    .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use sqlx::PgPool;

    use super::*;
    use crate::modules::landing::domain::{build_overview, published_sections};

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[sqlx::test(migrations = "./migrations")]
    async fn saves_draft_publishes_and_discards_across_sections(pool: PgPool) -> TestResult {
        let user_id = Uuid::new_v4();
        let initial = find_all_sections(&pool).await?;
        assert_eq!(initial.len(), 0);
        assert!(!build_overview(&initial).has_unpublished_changes);
        assert_eq!(publish_all(&pool, user_id).await?, 0);

        let doc1 = json!({ "title": "V1" });
        save_draft(&pool, LandingSectionKey::Closing, &doc1, user_id).await?;
        let after_draft = find_all_sections(&pool).await?;
        assert!(build_overview(&after_draft).has_unpublished_changes);
        assert_eq!(published_sections(&after_draft).closing, None);

        assert_eq!(publish_all(&pool, user_id).await?, 1);
        let after_pub = find_all_sections(&pool).await?;
        assert!(!build_overview(&after_pub).has_unpublished_changes);
        assert_eq!(published_sections(&after_pub).closing, Some(doc1.clone()));

        let doc2 = json!({ "title": "V2" });
        save_draft(&pool, LandingSectionKey::Closing, &doc2, user_id).await?;
        discard_all(&pool).await?;
        let after_discard = find_all_sections(&pool).await?;
        assert!(!build_overview(&after_discard).has_unpublished_changes);
        assert_eq!(published_sections(&after_discard).closing, Some(doc1));
        Ok(())
    }
}
