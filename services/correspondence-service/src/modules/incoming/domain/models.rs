use jiff::Timestamp;
use jiff::civil::Date;
use platform_core::actor_names;
use platform_core::error::AppError;
use platform_core::pagination::SortOrder;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::categories::domain::validate_year;
use crate::modules::incoming::domain::enums::{
    DispositionStatus, IncomingDispositionStatus, IncomingLetterSortBy, IncomingLetterUrgency,
};
use crate::modules::incoming::domain::validation::parse_positive_agenda_number;

const MAX_SEARCH_CHARS: usize = 150;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct DispositionDto {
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
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct IncomingLetter {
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
    pub disposition_status: IncomingDispositionStatus,
    pub dispositions: Vec<DispositionDto>,
    pub created_by_id: Uuid,
    pub created_by_name: Option<String>,
    pub updated_by_id: Option<Uuid>,
    pub updated_by_name: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

actor_names!(DispositionDto { assigned_by_id => assigned_by_name, updated_by_id => updated_by_name });
actor_names!(IncomingLetter { created_by_id => created_by_name, updated_by_id => updated_by_name; dispositions });

impl IncomingLetter {
    pub(crate) fn set_dispositions(&mut self, dispositions: Vec<DispositionDto>) {
        self.disposition_status =
            IncomingDispositionStatus::of(dispositions.iter().map(|item| item.status));
        self.dispositions = dispositions;
    }
}

#[derive(Debug, Clone)]
pub(crate) struct IncomingFileMeta {
    pub storage_key: String,
    pub original_name: String,
    pub mime_type: String,
    pub size_bytes: i32,
}

#[derive(Debug, Clone)]
pub struct ListIncomingLettersFilter {
    pub page: i64,
    pub limit: i64,
    pub offset: i64,
    pub year: Option<i32>,
    pub urgency: Option<IncomingLetterUrgency>,
    pub disposition_status: Option<IncomingDispositionStatus>,
    pub search: Option<String>,
    pub search_agenda_number: Option<i32>,
    pub sort_by: IncomingLetterSortBy,
    pub sort_order: SortOrder,
}

impl ListIncomingLettersFilter {
    pub fn normalize(mut self) -> Result<Self, AppError> {
        self.page = self.page.max(1);
        self.limit = self.limit.clamp(1, 100);
        self.offset = (self.page - 1).saturating_mul(self.limit);
        if let Some(year) = self.year {
            validate_year(year)?;
        }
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
