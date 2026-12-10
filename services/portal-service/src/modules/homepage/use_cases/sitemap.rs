use chrono::{DateTime, Utc};
use platform_core::error::AppError;

use super::super::domain::SitemapEntryDto;
use crate::modules::{agenda, gallery, pages, posts};
use crate::state::PortalState;

const STATIC_SITEMAP_PATHS: [&str; 6] = [
    "/",
    "/berita",
    "/artikel",
    "/pengumuman",
    "/agenda",
    "/galeri",
];

async fn collect_dynamic_entries(
    state: &PortalState,
    now: DateTime<Utc>,
) -> Result<Vec<SitemapEntryDto>, AppError> {
    let (post_rows, agenda_rows, album_rows, page_rows) = tokio::try_join!(
        posts::find_visible_for_sitemap(&state.pool, now),
        agenda::find_visible_for_sitemap(&state.pool, now),
        gallery::find_visible_for_sitemap(&state.pool, now),
        pages::find_visible_for_sitemap(&state.pool, now),
    )?;
    let mut entries = Vec::with_capacity(
        post_rows.len() + agenda_rows.len() + album_rows.len() + page_rows.len(),
    );
    for (post_type, slug, updated_at) in post_rows {
        entries.push(SitemapEntryDto {
            path: format!("/{}/{slug}", post_type.as_public_path()),
            last_modified: updated_at,
        });
    }
    for (slug, updated_at) in agenda_rows {
        entries.push(SitemapEntryDto {
            path: format!("/agenda/{slug}"),
            last_modified: updated_at,
        });
    }
    for (slug, updated_at) in album_rows {
        entries.push(SitemapEntryDto {
            path: format!("/galeri/{slug}"),
            last_modified: updated_at,
        });
    }
    for (slug, updated_at) in page_rows {
        entries.push(SitemapEntryDto {
            path: format!("/{slug}"),
            last_modified: updated_at,
        });
    }
    Ok(entries)
}

pub(crate) async fn get_sitemap(state: &PortalState) -> Result<Vec<SitemapEntryDto>, AppError> {
    state
        .public_cache
        .get_or_load("public:sitemap".to_owned(), || async {
            let now = Utc::now();
            let dynamic = collect_dynamic_entries(state, now).await?;
            let newest = dynamic
                .iter()
                .map(|entry| entry.last_modified)
                .max()
                .unwrap_or(now);
            let mut all = Vec::with_capacity(STATIC_SITEMAP_PATHS.len() + dynamic.len());
            for path in STATIC_SITEMAP_PATHS {
                all.push(SitemapEntryDto {
                    path: path.to_owned(),
                    last_modified: newest,
                });
            }
            all.extend(dynamic);
            Ok(all)
        })
        .await
}
