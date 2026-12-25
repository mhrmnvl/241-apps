use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::shared::enums::AdmissionNotificationType;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct NotificationRow {
    pub id: Uuid,
    pub application_id: Uuid,
    pub kind: AdmissionNotificationType,
    pub title: String,
    pub message: String,
    pub read_at: Option<Timestamp>,
    pub created_at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct NotificationDto {
    pub id: Uuid,
    pub application_id: Uuid,
    #[serde(rename = "type")]
    pub kind: AdmissionNotificationType,
    pub title: String,
    pub message: String,
    pub read_at: Option<Timestamp>,
    pub created_at: Timestamp,
}

impl From<NotificationRow> for NotificationDto {
    fn from(row: NotificationRow) -> Self {
        Self {
            id: row.id,
            application_id: row.application_id,
            kind: row.kind,
            title: row.title,
            message: row.message,
            read_at: row.read_at,
            created_at: row.created_at,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct NotificationListMeta {
    pub unread_count: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct NotificationsReadDto {
    pub success: bool,
    pub updated_count: i64,
}
