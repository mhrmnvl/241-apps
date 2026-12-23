use jiff::Timestamp;
use platform_core::error::AppError;
use tokio::task::JoinSet;

use super::super::domain::{
    HomepageItemDto, HomepageResponseDto, HomepageSectionDto, HomepageSectionKind,
    HomepageSectionRecord,
};
use super::super::repo;
use crate::modules::{agenda, gallery, posts};
use crate::shared::visibility::PostType;
use crate::state::PortalState;

const HOMEPAGE_CACHE_KEY: &str = "public:homepage";

async fn fetch_section_items(
    state: &PortalState,
    key: &str,
    limit: i64,
    now: Timestamp,
) -> Result<Vec<HomepageItemDto>, AppError> {
    match key {
        "berita" => {
            let items = posts::find_latest_public(state, PostType::News, limit, now).await?;
            Ok(items.into_iter().map(HomepageItemDto::Post).collect())
        }
        "pengumuman" => {
            let items =
                posts::find_latest_public(state, PostType::Announcement, limit, now).await?;
            Ok(items.into_iter().map(HomepageItemDto::Post).collect())
        }
        "agenda" => {
            let items = agenda::find_upcoming(&state.pool, limit, now).await?;
            Ok(items.into_iter().map(HomepageItemDto::Agenda).collect())
        }
        "galeri" => {
            let items = gallery::find_latest_public_albums(&state.pool, limit, now).await?;
            Ok(items.into_iter().map(HomepageItemDto::Album).collect())
        }
        _ => Ok(Vec::new()),
    }
}

async fn resolve_section(
    state: PortalState,
    row: HomepageSectionRecord,
    now: Timestamp,
) -> Option<(HomepageSectionDto, bool)> {
    let kind = HomepageSectionKind::from_section_key(&row.key)?;
    let limit = i64::from(row.item_count.clamp(1, 12));
    let (items, degraded) = match fetch_section_items(&state, &row.key, limit, now).await {
        Ok(items) => (items, false),
        Err(err) => {
            tracing::error!(
                section = %row.key,
                error = %err,
                "failed to load a homepage section; returning an empty list"
            );
            (Vec::new(), true)
        }
    };
    Some((
        HomepageSectionDto {
            key: row.key,
            display_order: row.display_order,
            kind,
            items,
        },
        degraded,
    ))
}

async fn load_enabled_sections_concurrently(
    state: &PortalState,
    enabled: Vec<HomepageSectionRecord>,
    now: Timestamp,
) -> (Vec<HomepageSectionDto>, bool) {
    let mut set = JoinSet::new();
    let count = enabled.len();
    for (idx, row) in enabled.into_iter().enumerate() {
        let state_cloned = state.clone();
        set.spawn(async move { (idx, resolve_section(state_cloned, row, now).await) });
    }
    let mut slots: Vec<Option<HomepageSectionDto>> = vec![None; count];
    let mut any_degraded = false;
    while let Some(joined) = set.join_next().await {
        match joined {
            Ok((idx, Some((section, degraded)))) => {
                any_degraded |= degraded;
                if let Some(slot) = slots.get_mut(idx) {
                    *slot = Some(section);
                }
            }
            Ok((_, None)) => {}
            Err(err) => {
                any_degraded = true;
                tracing::error!(error = %err, "homepage section task stopped abnormally");
            }
        }
    }
    (slots.into_iter().flatten().collect(), any_degraded)
}

pub(crate) async fn get_public_homepage(
    state: &PortalState,
) -> Result<HomepageResponseDto, AppError> {
    let (cached, generation) = state
        .public_cache
        .get_json_with_generation::<HomepageResponseDto>(HOMEPAGE_CACHE_KEY)
        .await;
    if let Some(parsed) = cached {
        return Ok(parsed);
    }

    let enabled = repo::list_enabled_sections(&state.pool).await?;
    let (sections, any_degraded) =
        load_enabled_sections_concurrently(state, enabled, Timestamp::now()).await;
    let dto = HomepageResponseDto { sections };
    if !any_degraded {
        state
            .public_cache
            .insert_json_if_generation(HOMEPAGE_CACHE_KEY.to_owned(), &dto, generation)
            .await;
    }
    Ok(dto)
}
