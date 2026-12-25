use platform_core::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use super::slug::to_unique_slug;
use super::visibility::{PostType, advisory_lock_key};

const COMPARED_PREFIX_LEN: usize = 200;

#[derive(Debug, Clone, Copy)]
pub(crate) enum SlugTable {
    Agenda,
    Album,
    Page,
    Post(PostType),
}

impl SlugTable {
    fn lock_key(self, slug: &str) -> i64 {
        match self {
            Self::Agenda => advisory_lock_key("agenda_slug", slug),
            Self::Album => advisory_lock_key("album_slug", slug),
            Self::Page => advisory_lock_key("page_slug", slug),
            Self::Post(kind) => {
                advisory_lock_key("post_slug", &format!("{}:{slug}", kind.as_str()))
            }
        }
    }

    fn post_type(self) -> Option<&'static str> {
        match self {
            Self::Post(kind) => Some(kind.as_str()),
            Self::Agenda | Self::Album | Self::Page => None,
        }
    }

    fn similar_slugs_query(self) -> &'static str {
        match self {
            Self::Agenda => "SELECT slug FROM portal_agenda_entries WHERE starts_with(slug, $1)",
            Self::Album => "SELECT slug FROM portal_gallery_albums WHERE starts_with(slug, $1)",
            Self::Page => {
                "SELECT slug FROM portal_pages WHERE starts_with(slug, $1)
                 UNION
                 SELECT slug FROM portal_page_slug_history WHERE starts_with(slug, $1)"
            }
            Self::Post(_) => {
                "SELECT slug FROM portal_posts WHERE starts_with(slug, $1) AND type = $2
                 UNION
                 SELECT slug FROM portal_post_slug_history
                 WHERE starts_with(slug, $1) AND type = $2"
            }
        }
    }

    fn owned_by_another_query(self) -> &'static str {
        match self {
            Self::Agenda => {
                "SELECT EXISTS(SELECT 1 FROM portal_agenda_entries WHERE slug = $1 AND id <> $2),
                        FALSE"
            }
            Self::Album => {
                "SELECT EXISTS(SELECT 1 FROM portal_gallery_albums WHERE slug = $1 AND id <> $2),
                        FALSE"
            }
            Self::Page => {
                "SELECT EXISTS(SELECT 1 FROM portal_pages WHERE slug = $1 AND id <> $2),
                        EXISTS(SELECT 1 FROM portal_page_slug_history
                               WHERE slug = $1 AND page_id <> $2)"
            }
            Self::Post(_) => {
                "SELECT EXISTS(SELECT 1 FROM portal_posts
                               WHERE slug = $1 AND id <> $2 AND type = $3),
                        EXISTS(SELECT 1 FROM portal_post_slug_history
                               WHERE slug = $1 AND post_id <> $2 AND type = $3)"
            }
        }
    }
}

async fn lock_slug_tx(
    tx: &mut Transaction<'_, Postgres>,
    table: SlugTable,
    slug: &str,
) -> Result<(), AppError> {
    sqlx::query("SELECT pg_advisory_xact_lock($1)")
        .bind(table.lock_key(slug))
        .execute(&mut **tx)
        .await?;
    Ok(())
}

pub(crate) async fn new_slug_tx(
    tx: &mut Transaction<'_, Postgres>,
    table: SlugTable,
    base: &str,
) -> Result<String, AppError> {
    lock_slug_tx(tx, table, base).await?;
    let prefix = base.get(..COMPARED_PREFIX_LEN).unwrap_or(base);
    let query = sqlx::query_scalar(table.similar_slugs_query()).bind(prefix);
    let query = match table.post_type() {
        Some(post_type) => query.bind(post_type),
        None => query,
    };
    let taken: Vec<String> = query.fetch_all(&mut **tx).await?;
    to_unique_slug(base, &taken)
}

pub(crate) async fn changed_slug_tx(
    tx: &mut Transaction<'_, Postgres>,
    table: SlugTable,
    owner_id: Uuid,
    current: &str,
    requested: Option<&str>,
) -> Result<String, AppError> {
    let Some(next) = requested.filter(|next| *next != current) else {
        return Ok(current.to_owned());
    };
    lock_slug_tx(tx, table, next).await?;
    let query = sqlx::query_as(table.owned_by_another_query())
        .bind(next)
        .bind(owner_id);
    let query = match table.post_type() {
        Some(post_type) => query.bind(post_type),
        None => query,
    };
    let (in_use, used_before): (bool, bool) = query.fetch_one(&mut **tx).await?;
    if in_use {
        return Err(AppError::conflict("DUPLICATE_SLUG"));
    }
    if used_before {
        return Err(AppError::conflict("SLUG_USED_BEFORE"));
    }
    Ok(next.to_owned())
}

pub(crate) fn map_slug_conflict(err: sqlx::Error) -> AppError {
    if let sqlx::Error::Database(ref db) = err
        && db.code().as_deref() == Some("23505")
    {
        return AppError::conflict("DUPLICATE_SLUG");
    }
    AppError::from(err)
}
