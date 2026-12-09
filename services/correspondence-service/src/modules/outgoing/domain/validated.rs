use chrono::{DateTime, NaiveDate, Utc};
use platform_core::patch::PatchField;
use uuid::Uuid;

use crate::modules::categories::domain::LetterLayoutType;
use crate::modules::outgoing::domain::enums::{OutgoingLetterMode, OutgoingLetterStatus};
use crate::modules::outgoing::snapshot::{LetterheadSnapshot, SignerSnapshot};
use crate::shared::decree::DecreeSections;

#[expect(
    clippy::struct_excessive_bools,
    reason = "Validated create payload mirrors outgoing letter display and digital flags"
)]
#[derive(Debug, Clone)]
pub(crate) struct ValidatedCreateOutgoing {
    pub category_id: Uuid,
    pub template_id: Option<Uuid>,
    pub mode: OutgoingLetterMode,
    pub layout_type: LetterLayoutType,
    pub letter_date: NaiveDate,
    pub letter_year: i32,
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
    pub notes: Option<String>,
    pub issue_immediately: bool,
}

#[derive(Debug, Clone)]
pub(crate) struct ValidatedReserveOutgoing {
    pub category_id: Uuid,
    pub mode: OutgoingLetterMode,
    pub layout_type: LetterLayoutType,
    pub letter_date: NaiveDate,
    pub letter_year: i32,
    pub hijri_date_text: Option<String>,
    pub city: String,
    pub subject: String,
    pub recipient_summary: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone)]
pub(crate) struct ValidatedUpdateOutgoing {
    pub category_id: Option<Uuid>,
    pub template_id: PatchField<Uuid>,
    pub mode: Option<OutgoingLetterMode>,
    pub layout_type: Option<LetterLayoutType>,
    pub letter_date: Option<NaiveDate>,
    pub letter_year: Option<i32>,
    pub hijri_date_text: PatchField<String>,
    pub city: Option<String>,
    pub subject: Option<String>,
    pub recipient_summary: PatchField<String>,
    pub attachment_label: Option<String>,
    pub show_recipient_block: Option<bool>,
    pub recipient_html: PatchField<String>,
    pub show_basmalah: Option<bool>,
    pub show_hijri_date: Option<bool>,
    pub show_closing_motto: Option<bool>,
    pub body_html: PatchField<String>,
    pub decree_sections: PatchField<DecreeSections>,
    pub has_appendix: Option<bool>,
    pub appendix_title: PatchField<String>,
    pub appendix_html: PatchField<String>,
    pub signer_id: PatchField<Uuid>,
    pub use_digital_signature: Option<bool>,
    pub use_digital_stamp: Option<bool>,
    pub subject_entity_type: PatchField<String>,
    pub subject_entity_id: PatchField<Uuid>,
    pub notes: PatchField<String>,
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "Insert record mirrors outgoing_letters table columns"
)]
#[derive(Debug, Clone)]
pub(crate) struct NewOutgoingLetterRecord {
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
    pub issued_at: Option<DateTime<Utc>>,
    pub issued_by_id: Option<Uuid>,
    pub notes: Option<String>,
    pub created_by_id: Uuid,
}

#[derive(Debug, Clone)]
pub(crate) struct ArchiveFileMeta {
    pub storage_key: String,
    pub original_name: String,
    pub mime_type: String,
    pub size_bytes: i32,
}
