mod domain;
mod http;
mod repo;
mod use_cases;

use axum::Router;
use platform_core::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::state::PortalState;

#[allow(unused_imports, reason = "consumed by posts module")]
pub(crate) use domain::PostCategoryRefDto;
pub(crate) use domain::PostTagRefDto;
pub(crate) use http::TaxonomyApi;

pub(crate) fn router() -> Router<PortalState> {
    http::router()
}

#[allow(dead_code, reason = "consumed by posts module")]
pub(crate) async fn resolve_or_create_tags_tx(
    tx: &mut Transaction<'_, Postgres>,
    names: &[String],
) -> Result<Vec<PostTagRefDto>, AppError> {
    use_cases::tags::resolve_or_create_tags_tx(tx, names).await
}

#[allow(dead_code, reason = "consumed by posts module")]
pub(crate) async fn set_post_tags_tx(
    tx: &mut Transaction<'_, Postgres>,
    post_id: Uuid,
    tag_ids: &[Uuid],
) -> Result<(), AppError> {
    use_cases::tags::set_post_tags_tx(tx, post_id, tag_ids).await
}

#[cfg(test)]
mod tests {
    use sqlx::PgPool;
    use uuid::Uuid;

    use super::{resolve_or_create_tags_tx, set_post_tags_tx};

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[sqlx::test(migrations = "./migrations")]
    async fn resolve_or_create_tags_tx_upserts_and_validates(pool: PgPool) -> TestResult {
        let mut tx = pool.begin().await?;
        let existing_id: Uuid = sqlx::query_scalar(
            "INSERT INTO portal_tags (name, slug) VALUES ('Kepramukaan', 'pramuka') RETURNING id",
        )
        .fetch_one(&mut *tx)
        .await?;

        let resolved = resolve_or_create_tags_tx(
            &mut tx,
            &[
                "  Pramuka ".to_owned(),
                "PRAMUKA!".to_owned(),
                "Olimpiade".to_owned(),
            ],
        )
        .await?;
        assert_eq!(resolved.len(), 2);
        assert_eq!(resolved[0].id, existing_id);
        assert_eq!(resolved[0].name, "Kepramukaan");
        assert_eq!(resolved[0].slug, "pramuka");
        assert_eq!(resolved[1].name, "Olimpiade");
        assert_eq!(resolved[1].slug, "olimpiade");
        assert_eq!(resolve_or_create_tags_tx(&mut tx, &[]).await?, Vec::new());
        assert!(
            resolve_or_create_tags_tx(&mut tx, &["!!!".to_owned()])
                .await
                .is_err()
        );
        tx.commit().await?;
        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn set_post_tags_tx_replaces_and_clears(pool: PgPool) -> TestResult {
        let mut tx = pool.begin().await?;
        let resolved =
            resolve_or_create_tags_tx(&mut tx, &["Satu".to_owned(), "Dua".to_owned()]).await?;
        let post_id: Uuid = sqlx::query_scalar(
            "INSERT INTO portal_posts (type, title, slug, summary, body, author_id)
             VALUES ('BERITA', 'Post Uji', 'post-uji', 'S', '<p>B</p>', $1)
             RETURNING id",
        )
        .bind(Uuid::new_v4())
        .fetch_one(&mut *tx)
        .await?;

        set_post_tags_tx(
            &mut tx,
            post_id,
            &[resolved[0].id, resolved[1].id, resolved[0].id],
        )
        .await?;
        let linked: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM portal_post_tags WHERE post_id = $1")
                .bind(post_id)
                .fetch_one(&mut *tx)
                .await?;
        assert_eq!(linked, 2);

        set_post_tags_tx(&mut tx, post_id, &[resolved[1].id]).await?;
        let replaced: Vec<Uuid> =
            sqlx::query_scalar("SELECT tag_id FROM portal_post_tags WHERE post_id = $1")
                .bind(post_id)
                .fetch_all(&mut *tx)
                .await?;
        assert_eq!(replaced, vec![resolved[1].id]);

        set_post_tags_tx(&mut tx, post_id, &[]).await?;
        let cleared: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM portal_post_tags WHERE post_id = $1")
                .bind(post_id)
                .fetch_one(&mut *tx)
                .await?;
        assert_eq!(cleared, 0);
        tx.commit().await?;
        Ok(())
    }
}
