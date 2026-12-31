use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use utoipa::ToSchema;
use uuid::Uuid;

pub const PUBLIC_MEDIA_PATH: &str = "/portal/public/media";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
pub enum PostType {
    #[serde(rename = "BERITA")]
    News,
    #[serde(rename = "ARTIKEL")]
    Article,
    #[serde(rename = "PENGUMUMAN")]
    Announcement,
}

impl PostType {
    pub fn from_public_path(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "berita" => Some(Self::News),
            "artikel" => Some(Self::Article),
            "pengumuman" => Some(Self::Announcement),
            _ => None,
        }
    }

    pub fn as_public_path(self) -> &'static str {
        match self {
            Self::News => "berita",
            Self::Article => "artikel",
            Self::Announcement => "pengumuman",
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::News => "BERITA",
            Self::Article => "ARTIKEL",
            Self::Announcement => "PENGUMUMAN",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ContentStatus {
    Draft,
    Scheduled,
    Published,
    Archived,
}

impl ContentStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "DRAFT",
            Self::Scheduled => "SCHEDULED",
            Self::Published => "PUBLISHED",
            Self::Archived => "ARCHIVED",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MediaUsageKind {
    Cover,
    Body,
    Attachment,
    AlbumPhoto,
    Profile,
}

impl MediaUsageKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Cover => "COVER",
            Self::Body => "BODY",
            Self::Attachment => "ATTACHMENT",
            Self::AlbumPhoto => "ALBUM_PHOTO",
            Self::Profile => "PROFILE",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AppKey {
    Academic,
    Admin,
    Admission,
    Inventory,
    Portal,
    Presence,
}

impl AppKey {
    pub fn as_lower(self) -> &'static str {
        match self {
            Self::Academic => "academic",
            Self::Admin => "admin",
            Self::Admission => "admission",
            Self::Inventory => "inventory",
            Self::Portal => "portal",
            Self::Presence => "presence",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum MediaVariant {
    Preview,
}

impl MediaVariant {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Preview => "preview",
        }
    }
}

pub fn extract_media_ids(html: &str) -> Vec<Uuid> {
    let prefix = "/portal/public/media/";
    let mut seen = HashSet::new();
    let mut ids = Vec::new();
    for (idx, _) in html.match_indices(prefix) {
        let start = idx + prefix.len();
        let Some(candidate) = html.get(start..start + 36) else {
            continue;
        };
        let boundary_ok = html
            .as_bytes()
            .get(start + 36)
            .is_none_or(|b| !b.is_ascii_hexdigit() && *b != b'-');
        if boundary_ok
            && let Ok(uuid) = Uuid::parse_str(candidate)
            && seen.insert(uuid)
        {
            ids.push(uuid);
        }
    }
    ids
}

fn push_uuid_field(obj: Option<&Value>, key: &str, seen: &mut HashSet<Uuid>, ids: &mut Vec<Uuid>) {
    if let Some(raw) = obj.and_then(|v| v.get(key)).and_then(Value::as_str)
        && let Ok(uuid) = Uuid::parse_str(raw.trim())
        && seen.insert(uuid)
    {
        ids.push(uuid);
    }
}

pub fn extract_editorial_image_ids(editorial: &Value) -> Vec<Uuid> {
    let mut seen = HashSet::new();
    let mut ids = Vec::new();
    if let Some(slides) = editorial
        .get("hero")
        .and_then(|hero| hero.get("slides"))
        .and_then(Value::as_array)
    {
        for slide in slides {
            push_uuid_field(Some(slide), "fileId", &mut seen, &mut ids);
        }
    }
    push_uuid_field(
        editorial.get("about"),
        "principalPhotoFileId",
        &mut seen,
        &mut ids,
    );
    ids
}

pub fn extract_editorial_download_ids(editorial: &Value) -> Vec<Uuid> {
    let mut seen = HashSet::new();
    let mut ids = Vec::new();
    let downloads = editorial.get("downloads").and_then(Value::as_array);
    for download in downloads.into_iter().flatten() {
        push_uuid_field(Some(download), "fileId", &mut seen, &mut ids);
    }
    ids
}

pub fn extract_editorial_file_ids(editorial: &Value) -> Vec<Uuid> {
    let mut ids = extract_editorial_image_ids(editorial);
    for id in extract_editorial_download_ids(editorial) {
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    ids
}

pub fn advisory_lock_key(ns: &str, key: &str) -> i64 {
    let mut hasher = Sha256::new();
    hasher.update(ns.as_bytes());
    hasher.update(b":");
    hasher.update(key.as_bytes());
    let digest = hasher.finalize();
    let mut buf = [0_u8; 8];
    for (slot, byte) in buf.iter_mut().zip(digest.iter()) {
        *slot = *byte;
    }
    i64::from_be_bytes(buf)
}
