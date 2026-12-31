use jiff::Timestamp;
use service_kit::error::AppError;
use uuid::Uuid;

use super::super::domain::{PageMetaDto, PageMetaType, default_site_meta, normalize_meta_path};
use super::super::static_pages::{post_type_of_section, static_page_title};
use crate::modules::{agenda, gallery, pages, posts};
use crate::shared::visibility::PUBLIC_MEDIA_PATH;
use crate::state::PortalState;

fn build_article_meta(
    base_url: &str,
    canonical_path: &str,
    title: String,
    description: String,
    cover_file_id: Option<Uuid>,
    published_at: Timestamp,
) -> PageMetaDto {
    let image_url =
        cover_file_id.map(|id| format!("{base_url}{PUBLIC_MEDIA_PATH}/{id}?variant=preview"));
    PageMetaDto {
        title,
        description,
        canonical_url: format!("{base_url}{canonical_path}"),
        image_url,
        meta_type: PageMetaType::Article,
        published_at: Some(published_at),
    }
}

async fn resolve_detail_meta(
    state: &PortalState,
    normalized: &str,
    now: Timestamp,
) -> Result<Option<PageMetaDto>, AppError> {
    let segments: Vec<&str> = normalized
        .trim_start_matches('/')
        .split('/')
        .filter(|s| !s.is_empty())
        .collect();
    let base = &state.portal_base_url;
    match segments.as_slice() {
        [slug] => {
            let rec = pages::find_public_meta(&state.pool, slug, now).await?;
            Ok(rec.map(|r| {
                build_article_meta(
                    base,
                    normalized,
                    r.title,
                    r.description,
                    None,
                    r.published_at,
                )
            }))
        }
        [section, slug] => resolve_section_detail_meta(state, normalized, section, slug, now).await,
        _ => Ok(None),
    }
}

async fn resolve_section_detail_meta(
    state: &PortalState,
    normalized: &str,
    section: &str,
    slug: &str,
    now: Timestamp,
) -> Result<Option<PageMetaDto>, AppError> {
    let base = &state.portal_base_url;
    if let Some(post_type) = post_type_of_section(section) {
        let rec = posts::find_public_meta(&state.pool, post_type, slug, now).await?;
        return Ok(rec.map(|r| {
            build_article_meta(
                base,
                normalized,
                r.title,
                r.description,
                r.cover_file_id,
                r.published_at,
            )
        }));
    }
    match section {
        "agenda" => {
            let rec = agenda::find_public_meta(&state.pool, slug, now).await?;
            Ok(rec.map(|r| {
                build_article_meta(
                    base,
                    normalized,
                    r.title,
                    r.description,
                    r.cover_file_id,
                    r.published_at,
                )
            }))
        }
        "gallery" => {
            let rec = gallery::find_public_meta(&state.pool, slug, now).await?;
            Ok(rec.map(|r| {
                build_article_meta(
                    base,
                    normalized,
                    r.title,
                    r.description,
                    r.cover_file_id,
                    r.published_at,
                )
            }))
        }
        _ => Ok(None),
    }
}

pub(crate) async fn get_public_meta(
    state: &PortalState,
    raw_path: Option<&str>,
) -> Result<PageMetaDto, AppError> {
    let normalized = normalize_meta_path(raw_path);
    let cache_key = format!("public:meta:{normalized}");
    state
        .public_cache
        .get_or_load(cache_key, || async {
            if let Some(title) = static_page_title(&normalized) {
                return Ok(PageMetaDto {
                    title: title.to_owned(),
                    ..default_site_meta(&state.portal_base_url, &normalized)
                });
            }
            resolve_detail_meta(state, &normalized, Timestamp::now())
                .await?
                .ok_or_else(|| AppError::not_found("PAGE_METADATA_NOT_FOUND"))
        })
        .await
}
