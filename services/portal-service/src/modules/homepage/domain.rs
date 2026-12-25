use jiff::Timestamp;
use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::modules::agenda::AgendaSummaryDto;
use crate::modules::gallery::AlbumSummaryDto;
use crate::modules::pages::PublicSearchPageItemDto;
use crate::modules::posts::PostSummaryDto;

pub(super) const DEFAULT_SITE_NAME: &str = "MTs Persis 241 Al-Ikhlash";
pub(super) const DEFAULT_SITE_DESCRIPTION: &str =
    "Profil resmi, kurikulum, berita, agenda, dan informasi MTs Persis 241 Al-Ikhlash.";
pub(super) const MAX_SEARCH_QUERY_LEN: usize = 100;
pub(super) const MIN_SEARCH_QUERY_LEN: usize = 2;
pub(super) const SEARCH_GROUP_LIMIT: i64 = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub(crate) enum HomepageSectionKind {
    Post,
    Agenda,
    Album,
}

impl HomepageSectionKind {
    pub(crate) fn from_section_key(key: &str) -> Option<Self> {
        match key {
            "berita" | "pengumuman" => Some(Self::Post),
            "agenda" => Some(Self::Agenda),
            "galeri" => Some(Self::Album),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(untagged)]
pub(crate) enum HomepageItemDto {
    Post(PostSummaryDto),
    Agenda(AgendaSummaryDto),
    Album(AlbumSummaryDto),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct HomepageSectionSettingDto {
    pub id: Uuid,
    pub key: String,
    pub item_count: i32,
    pub is_active: bool,
    pub display_order: i32,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateHomepageSectionInput {
    pub item_count: Option<i32>,
    pub is_active: Option<bool>,
    pub display_order: Option<i32>,
}

impl UpdateHomepageSectionInput {
    pub(crate) fn validate(&self) -> Result<(), AppError> {
        if let Some(count) = self.item_count
            && !(1..=12).contains(&count)
        {
            return Err(AppError::bad_request("FIELD_OUT_OF_RANGE")
                .with("field", "itemCount")
                .with("min", 1)
                .with("max", 12));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct HomepageSectionDto {
    pub key: String,
    pub display_order: i32,
    pub kind: HomepageSectionKind,
    #[schema(inline)]
    pub items: Vec<HomepageItemDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct HomepageResponseDto {
    pub sections: Vec<HomepageSectionDto>,
}

#[derive(Debug, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(super) struct PublicSearchQuery {
    pub search: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PublicSearchResponseDto {
    pub posts: Vec<PostSummaryDto>,
    pub pages: Vec<PublicSearchPageItemDto>,
    pub agendas: Vec<AgendaSummaryDto>,
    pub albums: Vec<AlbumSummaryDto>,
}

impl PublicSearchResponseDto {
    pub(crate) fn empty() -> Self {
        Self {
            posts: Vec::new(),
            pages: Vec::new(),
            agendas: Vec::new(),
            albums: Vec::new(),
        }
    }
}

#[derive(Debug, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(super) struct PublicMetaQuery {
    pub path: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub(crate) enum PageMetaType {
    Website,
    Article,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PageMetaDto {
    pub title: String,
    pub description: String,
    pub canonical_url: String,
    pub image_url: Option<String>,
    #[serde(rename = "type")]
    pub meta_type: PageMetaType,
    pub published_at: Option<Timestamp>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SitemapEntryDto {
    pub path: String,
    pub last_modified: Timestamp,
}

#[derive(Debug, Clone)]
pub(crate) struct HomepageSectionRecord {
    pub id: Uuid,
    pub key: String,
    pub item_count: i32,
    pub is_active: bool,
    pub display_order: i32,
}

pub(crate) fn to_setting_dto(row: HomepageSectionRecord) -> HomepageSectionSettingDto {
    HomepageSectionSettingDto {
        id: row.id,
        key: row.key,
        item_count: row.item_count,
        is_active: row.is_active,
        display_order: row.display_order,
    }
}

pub(crate) fn normalize_search_query(raw: Option<&str>) -> Result<String, AppError> {
    let trimmed = raw.unwrap_or("").trim();
    if trimmed.chars().count() > MAX_SEARCH_QUERY_LEN {
        return Err(AppError::bad_request("SEARCH_TOO_LONG").with("max", 100));
    }
    Ok(trimmed.to_owned())
}

pub(crate) fn normalize_meta_path(raw: Option<&str>) -> String {
    let stripped = raw
        .unwrap_or("/")
        .split(['?', '#'])
        .next()
        .unwrap_or("/")
        .trim();
    if stripped.is_empty() || stripped == "/" {
        return "/".to_owned();
    }
    let trimmed_end = stripped.trim_end_matches('/');
    if trimmed_end.is_empty() {
        return "/".to_owned();
    }
    if trimmed_end.starts_with('/') {
        trimmed_end.to_owned()
    } else {
        format!("/{trimmed_end}")
    }
}

pub(crate) fn is_static_portal_path(path: &str) -> bool {
    matches!(
        path,
        "/" | "/berita" | "/artikel" | "/pengumuman" | "/agenda" | "/galeri"
    )
}

pub(crate) fn default_site_meta(base_url: &str, normalized_path: &str) -> PageMetaDto {
    PageMetaDto {
        title: DEFAULT_SITE_NAME.to_owned(),
        description: DEFAULT_SITE_DESCRIPTION.to_owned(),
        canonical_url: format!("{base_url}{normalized_path}"),
        image_url: None,
        meta_type: PageMetaType::Website,
        published_at: None,
    }
}
