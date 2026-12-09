use chrono::{DateTime, NaiveDate, Utc};
use chrono_tz::Tz;
use platform_core::error::AppError;
use platform_core::pagination::SortOrder;
use platform_core::time::jakarta_date;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::categories::domain::{LetterLayoutType, validate_year};
use crate::modules::outgoing::domain::enums::{
    OutgoingLetterMode, OutgoingLetterSortBy, OutgoingLetterStatus,
};
use crate::modules::outgoing::snapshot::{LetterheadSnapshot, SignerSnapshot};
use crate::shared::decree::DecreeSections;

const MAX_SEARCH_CHARS: usize = 150;

#[expect(
    clippy::struct_excessive_bools,
    reason = "OutgoingLetter mirrors the 46-field correspondence API contract and DB schema"
)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct OutgoingLetter {
    pub id: Uuid,
    pub category_id: Uuid,
    pub template_id: Option<Uuid>,
    pub mode: OutgoingLetterMode,
    pub status: OutgoingLetterStatus,
    pub layout_type: LetterLayoutType,
    pub letter_year: i32,
    pub sequence_number: Option<i32>,
    pub letter_number: Option<String>,
    pub letter_date: NaiveDate,
    pub hijri_date_text: Option<String>,
    pub city: String,
    pub subject: String,
    pub recipient_summary: Option<String>,
    pub attachment_label: String,
    pub show_recipient_block: bool,
    pub recipient_html: Option<String>,
    pub show_basmalah: bool,
    pub show_hijri_date: bool,
    pub show_closing_motto: bool,
    pub body_html: Option<String>,
    pub decree_sections: Option<DecreeSections>,
    pub has_appendix: bool,
    pub appendix_title: Option<String>,
    pub appendix_html: Option<String>,
    pub signer_id: Option<Uuid>,
    pub use_digital_signature: bool,
    pub use_digital_stamp: bool,
    pub subject_entity_type: Option<String>,
    pub subject_entity_id: Option<Uuid>,
    pub letterhead_snapshot: Option<LetterheadSnapshot>,
    pub signer_snapshot: Option<SignerSnapshot>,
    pub archive_file_storage_key: Option<String>,
    pub archive_file_original_name: Option<String>,
    pub archive_file_mime_type: Option<String>,
    pub archive_file_size_bytes: Option<i32>,
    pub issued_at: Option<DateTime<Utc>>,
    pub issued_by_id: Option<Uuid>,
    pub voided_at: Option<DateTime<Utc>>,
    pub voided_by_id: Option<Uuid>,
    pub void_reason: Option<String>,
    pub notes: Option<String>,
    pub created_by_id: Uuid,
    pub updated_by_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct ListOutgoingLettersFilter {
    pub page: i64,
    pub limit: i64,
    pub offset: i64,
    pub year: Option<i32>,
    pub category_id: Option<Uuid>,
    pub status: Option<OutgoingLetterStatus>,
    pub search: Option<String>,
    pub sort_by: OutgoingLetterSortBy,
    pub sort_order: SortOrder,
}

impl ListOutgoingLettersFilter {
    pub fn normalize(mut self) -> Result<Self, AppError> {
        self.page = self.page.max(1);
        self.limit = self.limit.clamp(1, 100);
        self.offset = (self.page - 1).saturating_mul(self.limit);
        if let Some(year) = self.year {
            validate_year(year)?;
        }
        if let Some(raw) = self.search {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                self.search = None;
            } else if trimmed.chars().count() > MAX_SEARCH_CHARS {
                return Err(AppError::bad_request(format!(
                    "Kata kunci pencarian maksimal {MAX_SEARCH_CHARS} karakter"
                )));
            } else {
                self.search = Some(trimmed.to_owned());
            }
        }
        Ok(self)
    }
}

#[must_use]
pub fn resolve_letter_date(requested: Option<NaiveDate>, now: DateTime<Utc>, tz: Tz) -> NaiveDate {
    requested.unwrap_or_else(|| jakarta_date(now, tz))
}
