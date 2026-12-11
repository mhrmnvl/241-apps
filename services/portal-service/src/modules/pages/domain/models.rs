use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::shared::slug::{DEFAULT_PLAIN_SUMMARY_LIMIT, to_plain_summary};
use crate::shared::visibility::ContentStatus;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PortalPageDto {
    pub id: Uuid,
    pub title: String,
    pub slug: String,
    pub body: String,
    pub meta_title: Option<String>,
    pub meta_description: Option<String>,
    pub status: ContentStatus,
    pub published_at: Option<DateTime<Utc>>,
    pub author_id: Uuid,
    pub version: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PublicPageDto {
    pub id: Uuid,
    pub title: String,
    pub slug: String,
    pub body: String,
    pub meta_title: String,
    pub meta_description: String,
    pub published_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct NavItemDto {
    pub id: Uuid,
    pub label: String,
    pub page_id: Option<Uuid>,
    pub route_key: Option<String>,
    pub external_url: Option<String>,
    pub display_order: i32,
    pub is_active: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PublicNavItemDto {
    pub id: Uuid,
    pub label: String,
    pub href: String,
    pub is_external: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PublicSearchPageItemDto {
    pub id: Uuid,
    pub title: String,
    pub slug: String,
    pub summary: String,
    pub published_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageMetaRecord {
    pub title: String,
    pub description: String,
    pub published_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub(crate) struct PageRecord {
    pub id: Uuid,
    pub title: String,
    pub slug: String,
    pub body: String,
    pub meta_title: Option<String>,
    pub meta_description: Option<String>,
    pub status: ContentStatus,
    pub published_at: Option<DateTime<Utc>>,
    pub author_id: Uuid,
    pub version: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub(crate) struct NavItemRecord {
    pub id: Uuid,
    pub label: String,
    pub page_id: Option<Uuid>,
    pub route_key: Option<String>,
    pub external_url: Option<String>,
    pub display_order: i32,
    pub is_active: bool,
}

#[derive(Debug, Clone)]
pub(crate) struct PublicNavRecord {
    pub id: Uuid,
    pub label: String,
    pub page_slug: Option<String>,
    pub route_key: Option<String>,
    pub external_url: Option<String>,
}

pub(crate) fn non_blank_or(preferred: Option<String>, fallback: String) -> String {
    preferred
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
        .unwrap_or(fallback)
}

pub(crate) fn to_portal_page_dto(row: PageRecord) -> PortalPageDto {
    PortalPageDto {
        id: row.id,
        title: row.title,
        slug: row.slug,
        body: row.body,
        meta_title: row.meta_title,
        meta_description: row.meta_description,
        status: row.status,
        published_at: row.published_at,
        author_id: row.author_id,
        version: row.version,
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

fn plain_meta_description(preferred: Option<String>, body: &str) -> String {
    let plain = to_plain_summary(Some(body), DEFAULT_PLAIN_SUMMARY_LIMIT);
    non_blank_or(preferred, plain)
}

pub(crate) fn to_public_page_dto(
    row: PageRecord,
    fallback_published_at: DateTime<Utc>,
) -> PublicPageDto {
    PublicPageDto {
        id: row.id,
        title: row.title.clone(),
        slug: row.slug,
        meta_title: non_blank_or(row.meta_title, row.title),
        meta_description: plain_meta_description(row.meta_description, &row.body),
        body: row.body,
        published_at: row.published_at.unwrap_or(fallback_published_at),
        updated_at: row.updated_at,
    }
}

pub(crate) fn to_search_item_dto(
    row: PageRecord,
    fallback_published_at: DateTime<Utc>,
) -> PublicSearchPageItemDto {
    PublicSearchPageItemDto {
        id: row.id,
        title: row.title,
        slug: row.slug,
        summary: plain_meta_description(row.meta_description, &row.body),
        published_at: row.published_at.unwrap_or(fallback_published_at),
        updated_at: row.updated_at,
    }
}

pub(crate) fn to_nav_item_dto(row: NavItemRecord) -> NavItemDto {
    NavItemDto {
        id: row.id,
        label: row.label,
        page_id: row.page_id,
        route_key: row.route_key,
        external_url: row.external_url,
        display_order: row.display_order,
        is_active: row.is_active,
    }
}

pub(crate) fn to_public_nav_item_dto(row: PublicNavRecord) -> Option<PublicNavItemDto> {
    if let Some(url) = row.external_url {
        return Some(PublicNavItemDto {
            id: row.id,
            label: row.label,
            href: url,
            is_external: true,
        });
    }
    if let Some(slug) = row.page_slug {
        return Some(PublicNavItemDto {
            id: row.id,
            label: row.label,
            href: format!("/{slug}"),
            is_external: false,
        });
    }
    row.route_key.map(|key| {
        let href = if key.starts_with('/') {
            key
        } else {
            format!("/{key}")
        };
        PublicNavItemDto {
            id: row.id,
            label: row.label,
            href,
            is_external: false,
        }
    })
}
