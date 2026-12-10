use std::collections::HashSet;

use chrono::{DateTime, Utc};
use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::shared::error::FileUsageReference;
use crate::shared::visibility::MediaUsageKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaOwnerColumn {
    PostId,
    AgendaId,
    AlbumId,
    PageId,
    ProfileId,
}

#[derive(Debug, Clone)]
pub struct SyncMediaUsageCommand {
    pub column: MediaOwnerColumn,
    pub owner_id: Uuid,
    pub body: Option<String>,
    pub cover_file_id: Option<Uuid>,
    pub attachment_file_id: Option<Uuid>,
    pub album_photo_file_ids: Vec<Uuid>,
    pub profile_file_ids: Vec<Uuid>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum MediaUsageOwnerType {
    Post,
    Agenda,
    Album,
    Page,
    Profile,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct MediaUsageOwnerDto {
    pub kind: MediaUsageKind,
    pub owner_type: MediaUsageOwnerType,
    pub owner_id: Uuid,
    pub title: String,
    pub is_public: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct MediaUsageDto {
    pub file_id: Uuid,
    pub is_publicly_reachable: bool,
    pub used_by: Vec<MediaUsageOwnerDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct MediaLibraryItemDto {
    pub id: Uuid,
    pub filename: String,
    pub original_name: String,
    pub mime_type: String,
    pub size_bytes: i32,
    pub created_at: DateTime<Utc>,
    pub preview_url: String,
    pub public_url: String,
}

#[derive(Debug, Clone)]
pub(crate) struct PortalMediaFileRecord {
    pub id: Uuid,
    pub filename: String,
    pub original_name: String,
    pub mime_type: String,
    pub size_bytes: i32,
    pub storage_key: String,
    pub created_at: DateTime<Utc>,
}

pub(crate) fn parse_usage_kind(raw: &str) -> Result<MediaUsageKind, AppError> {
    match raw {
        "COVER" => Ok(MediaUsageKind::Cover),
        "BODY" => Ok(MediaUsageKind::Body),
        "ATTACHMENT" => Ok(MediaUsageKind::Attachment),
        "ALBUM_PHOTO" => Ok(MediaUsageKind::AlbumPhoto),
        "PROFILE" => Ok(MediaUsageKind::Profile),
        other => Err(AppError::internal(format!(
            "Jenis penggunaan media tidak dikenal: {other}"
        ))),
    }
}

pub(crate) fn format_usage_label(owner_type: MediaUsageOwnerType, title: &str) -> String {
    match owner_type {
        MediaUsageOwnerType::Post => format!("Konten \"{title}\""),
        MediaUsageOwnerType::Agenda => format!("Agenda \"{title}\""),
        MediaUsageOwnerType::Album => format!("Album \"{title}\""),
        MediaUsageOwnerType::Page => format!("Halaman \"{title}\""),
        MediaUsageOwnerType::Profile => "Profil Madrasah".to_owned(),
    }
}

pub(crate) fn build_file_usage_references(
    usages: &[MediaUsageOwnerDto],
    has_profile_draft: bool,
) -> Vec<FileUsageReference> {
    let mut seen = HashSet::new();
    let mut refs = Vec::new();
    for item in usages {
        if seen.insert((item.owner_type, item.owner_id)) {
            refs.push(FileUsageReference {
                label: format_usage_label(item.owner_type, &item.title),
                is_public: item.is_public,
            });
        }
    }
    if has_profile_draft {
        refs.push(FileUsageReference {
            label: "Draf Profil Madrasah".to_owned(),
            is_public: false,
        });
    }
    refs
}

pub(crate) fn collect_explicit_usages(cmd: &SyncMediaUsageCommand) -> Vec<(Uuid, MediaUsageKind)> {
    let mut out = Vec::new();
    if let Some(id) = cmd.cover_file_id {
        out.push((id, MediaUsageKind::Cover));
    }
    if let Some(id) = cmd.attachment_file_id {
        out.push((id, MediaUsageKind::Attachment));
    }
    for &id in &cmd.album_photo_file_ids {
        out.push((id, MediaUsageKind::AlbumPhoto));
    }
    for &id in &cmd.profile_file_ids {
        out.push((id, MediaUsageKind::Profile));
    }
    out
}

pub(crate) fn merge_unique_usages(
    explicit: Vec<(Uuid, MediaUsageKind)>,
    body_ids: Vec<Uuid>,
) -> Vec<(Uuid, MediaUsageKind)> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for pair in explicit {
        if seen.insert(pair) {
            out.push(pair);
        }
    }
    for id in body_ids {
        let pair = (id, MediaUsageKind::Body);
        if seen.insert(pair) {
            out.push(pair);
        }
    }
    out
}
