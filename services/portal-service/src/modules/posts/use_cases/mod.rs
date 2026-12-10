pub(crate) mod create_post;
pub(crate) mod discovery;
pub(crate) mod lifecycle;
pub(crate) mod lifecycle_delete;
pub(crate) mod public_reads;
pub(crate) mod reads;
pub(crate) mod update_post;

use std::collections::{HashMap, HashSet};
use std::future::Future;

use chrono::{DateTime, Utc};
use platform_core::audit_log::AuditLogEntry;
use platform_core::error::AppError;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::json;
use uuid::Uuid;

use super::domain::{
    PostAdminDetailDto, PostDetailDto, PostRecord, PostSummaryDto, to_admin_detail_dto,
    to_detail_dto, to_summary_dto,
};
use super::repo::queries;
use crate::platform::profile_lookup::ProfileLookupPort;
use crate::shared::public_cache::PublicCache;
use crate::shared::visibility::PostType;
use crate::state::PortalState;

const FALLBACK_AUTHOR_NAME: &str = "—";

pub(crate) async fn resolve_author_names(
    lookup: &dyn ProfileLookupPort,
    author_ids: &[Uuid],
) -> HashMap<Uuid, String> {
    let mut seen = HashSet::with_capacity(author_ids.len());
    let unique: Vec<Uuid> = author_ids
        .iter()
        .copied()
        .filter(|id| seen.insert(*id))
        .collect();
    if unique.is_empty() {
        return HashMap::new();
    }
    match lookup.find_by_user_ids(&unique).await {
        Ok(profiles) => profiles
            .into_iter()
            .map(|(id, profile)| (id, profile.name))
            .collect(),
        Err(err) => {
            tracing::warn!(error = %err, "author profile lookup failed; using fallback name");
            HashMap::new()
        }
    }
}

pub(crate) fn author_name_for(names: &HashMap<Uuid, String>, author_id: Uuid) -> String {
    names
        .get(&author_id)
        .cloned()
        .unwrap_or_else(|| FALLBACK_AUTHOR_NAME.to_owned())
}

pub(crate) async fn hydrate_admin_detail(
    state: &PortalState,
    row: PostRecord,
) -> Result<PostAdminDetailDto, AppError> {
    let mut tags_map = queries::find_tags_by_post_ids(&state.pool, &[row.id]).await?;
    let tags = tags_map.remove(&row.id).unwrap_or_default();
    let names = resolve_author_names(state.profile_lookup.as_ref(), &[row.author_id]).await;
    let author_name = author_name_for(&names, row.author_id);
    Ok(to_admin_detail_dto(row, author_name, tags))
}

pub(crate) async fn hydrate_public_detail(
    state: &PortalState,
    row: PostRecord,
    fallback_published_at: DateTime<Utc>,
) -> Result<PostDetailDto, AppError> {
    let mut tags_map = queries::find_tags_by_post_ids(&state.pool, &[row.id]).await?;
    let tags = tags_map.remove(&row.id).unwrap_or_default();
    let names = resolve_author_names(state.profile_lookup.as_ref(), &[row.author_id]).await;
    let author_name = author_name_for(&names, row.author_id);
    Ok(to_detail_dto(row, author_name, tags, fallback_published_at))
}

pub(crate) async fn hydrate_summary_list(
    state: &PortalState,
    rows: Vec<PostRecord>,
) -> Result<Vec<PostSummaryDto>, AppError> {
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let post_ids: Vec<Uuid> = rows.iter().map(|r| r.id).collect();
    let author_ids: Vec<Uuid> = rows.iter().map(|r| r.author_id).collect();
    let mut tags_map = queries::find_tags_by_post_ids(&state.pool, &post_ids).await?;
    let names = resolve_author_names(state.profile_lookup.as_ref(), &author_ids).await;
    Ok(rows
        .into_iter()
        .map(|row| {
            let author_name = author_name_for(&names, row.author_id);
            let tags = tags_map.remove(&row.id).unwrap_or_default();
            to_summary_dto(row, author_name, tags)
        })
        .collect())
}

pub(crate) async fn cached_public<T, F, Fut>(
    cache: &PublicCache,
    key: &str,
    loader: F,
) -> Result<T, AppError>
where
    T: Serialize + DeserializeOwned,
    F: FnOnce() -> Fut,
    Fut: Future<Output = Result<T, AppError>>,
{
    if let Some(cached) = cache.get_json(key).await
        && let Ok(parsed) = serde_json::from_value::<T>(cached)
    {
        return Ok(parsed);
    }
    let data = loader().await?;
    if let Ok(json) = serde_json::to_value(&data) {
        cache.insert_json(key.to_owned(), json).await;
    }
    Ok(data)
}

pub(crate) fn post_audit_entry(
    actor_id: Uuid,
    action: &str,
    post_id: Uuid,
    post_type: PostType,
    title: &str,
    slug: &str,
) -> AuditLogEntry {
    AuditLogEntry {
        user_id: Some(actor_id.to_string()),
        action: action.to_owned(),
        resource: "portal-post".to_owned(),
        resource_id: Some(post_id.to_string()),
        metadata: Some(json!({
            "type": post_type.as_str(),
            "title": title,
            "slug": slug,
        })),
        ip_address: None,
        user_agent: None,
    }
}
