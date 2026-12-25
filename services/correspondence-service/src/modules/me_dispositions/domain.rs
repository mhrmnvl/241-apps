use jiff::Timestamp;
use jiff::civil::Date;
use platform_core::actor_names;
use platform_core::error::AppError;
use platform_core::patch::PatchField;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::incoming::domain::{
    DispositionStatus, IncomingLetterUrgency, parse_positive_agenda_number,
};

const MAX_SEARCH_CHARS: usize = 150;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct MyDispositionIncomingLetter {
    pub id: Uuid,
    pub agenda_year: i32,
    pub agenda_number: i32,
    pub origin_letter_number: String,
    pub letter_date: Date,
    pub received_date: Date,
    pub sender_name: String,
    pub subject: String,
    pub urgency: IncomingLetterUrgency,
    pub summary: Option<String>,
    pub file_storage_key: Option<String>,
    pub file_original_name: Option<String>,
    pub file_mime_type: Option<String>,
    pub file_size_bytes: Option<i32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct MyDisposition {
    pub id: Uuid,
    pub incoming_letter_id: Uuid,
    pub assignee_user_id: Uuid,
    pub assignee_name_snapshot: String,
    pub assignee_position_snapshot: Option<String>,
    pub instruction: String,
    pub due_date: Option<Date>,
    pub status: DispositionStatus,
    pub completion_note: Option<String>,
    pub assigned_by_id: Uuid,
    pub assigned_by_name: Option<String>,
    pub updated_by_id: Option<Uuid>,
    pub updated_by_name: Option<String>,
    pub completed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub incoming_letter: MyDispositionIncomingLetter,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateMyDispositionInput {
    pub status: Option<DispositionStatus>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub completion_note: PatchField<String>,
}

#[derive(Debug, Clone)]
pub struct ListMyDispositionsFilter {
    pub page: i64,
    pub limit: i64,
    pub offset: i64,
    pub status: Option<DispositionStatus>,
    pub search: Option<String>,
    pub search_agenda_number: Option<i32>,
}

actor_names!(MyDisposition { assigned_by_id => assigned_by_name, updated_by_id => updated_by_name });

impl ListMyDispositionsFilter {
    pub fn normalize(mut self) -> Result<Self, AppError> {
        self.page = self.page.max(1);
        self.limit = self.limit.clamp(1, 100);
        self.offset = (self.page - 1).saturating_mul(self.limit);
        self.search_agenda_number = None;
        if let Some(raw) = self.search {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                self.search = None;
            } else if trimmed.chars().count() > MAX_SEARCH_CHARS {
                return Err(AppError::bad_request("SEARCH_TOO_LONG").with("max", MAX_SEARCH_CHARS));
            } else {
                self.search_agenda_number = parse_positive_agenda_number(trimmed);
                self.search = Some(trimmed.to_owned());
            }
        }
        Ok(self)
    }
}
