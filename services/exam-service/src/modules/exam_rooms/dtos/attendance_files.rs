use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::modules::exam_rooms::domain::attendance_scope::{AttendanceFile, AttendanceKind};

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub struct AttendanceListQuery {
    pub kind: Option<AttendanceKind>,
    pub day: Option<String>,
}

#[derive(Debug, Clone, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AttendanceUploadForm {
    pub kind: AttendanceKind,
    #[schema(example = "2026-11-18")]
    pub day: String,
    #[serde(rename = "roomId")]
    pub room_id: Option<Uuid>,
    #[serde(rename = "slotId")]
    pub slot_id: Option<Uuid>,
    #[schema(value_type = String, format = Binary)]
    pub file: String,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AttendanceFileDto {
    pub id: Uuid,
    pub kind: AttendanceKind,
    pub day: String,
    pub room_id: Option<Uuid>,
    pub slot_id: Option<Uuid>,
    pub original_name: String,
    pub size_bytes: i32,
    pub uploaded_at: DateTime<Utc>,
    pub uploaded_by_id: Uuid,
}

impl From<AttendanceFile> for AttendanceFileDto {
    fn from(file: AttendanceFile) -> Self {
        Self {
            id: file.id,
            kind: file.kind,
            day: file.day,
            room_id: file.room_id,
            slot_id: file.slot_id,
            original_name: file.original_name,
            size_bytes: file.size_bytes,
            uploaded_at: file.uploaded_at,
            uploaded_by_id: file.uploaded_by_id,
        }
    }
}
