use chrono::NaiveDate;
use platform_core::patch::PatchField;
use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::categories::domain::LetterLayoutType;
use crate::modules::outgoing::domain::enums::{CreateOutgoingLetterMode, OutgoingLetterMode};
use crate::shared::decree::DecreeSections;

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateOutgoingLetterInput {
    pub category_id: Uuid,
    pub template_id: Option<Uuid>,
    pub mode: Option<CreateOutgoingLetterMode>,
    pub layout_type: Option<LetterLayoutType>,
    pub letter_date: Option<NaiveDate>,
    pub hijri_date_text: Option<String>,
    pub city: Option<String>,
    pub subject: Option<String>,
    pub recipient_summary: Option<String>,
    pub attachment_label: Option<String>,
    pub show_recipient_block: Option<bool>,
    pub recipient_html: Option<String>,
    pub show_basmalah: Option<bool>,
    pub show_hijri_date: Option<bool>,
    pub show_closing_motto: Option<bool>,
    pub body_html: Option<String>,
    pub decree_sections: Option<DecreeSections>,
    pub has_appendix: Option<bool>,
    pub appendix_title: Option<String>,
    pub appendix_html: Option<String>,
    pub signer_id: Option<Uuid>,
    pub use_digital_signature: Option<bool>,
    pub use_digital_stamp: Option<bool>,
    pub subject_entity_type: Option<String>,
    pub subject_entity_id: Option<Uuid>,
    pub notes: Option<String>,
    pub issue_immediately: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ReserveOutgoingLetterInput {
    pub category_id: Uuid,
    pub mode: Option<OutgoingLetterMode>,
    pub layout_type: Option<LetterLayoutType>,
    pub letter_date: Option<NaiveDate>,
    pub hijri_date_text: Option<String>,
    pub city: Option<String>,
    pub subject: Option<String>,
    pub recipient_summary: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateOutgoingLetterInput {
    pub category_id: Option<Uuid>,
    #[serde(default)]
    #[schema(value_type = Option<Uuid>)]
    pub template_id: PatchField<Uuid>,
    pub mode: Option<OutgoingLetterMode>,
    pub layout_type: Option<LetterLayoutType>,
    pub letter_date: Option<NaiveDate>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub hijri_date_text: PatchField<String>,
    pub city: Option<String>,
    pub subject: Option<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub recipient_summary: PatchField<String>,
    pub attachment_label: Option<String>,
    pub show_recipient_block: Option<bool>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub recipient_html: PatchField<String>,
    pub show_basmalah: Option<bool>,
    pub show_hijri_date: Option<bool>,
    pub show_closing_motto: Option<bool>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub body_html: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<DecreeSections>)]
    pub decree_sections: PatchField<DecreeSections>,
    pub has_appendix: Option<bool>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub appendix_title: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub appendix_html: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<Uuid>)]
    pub signer_id: PatchField<Uuid>,
    pub use_digital_signature: Option<bool>,
    pub use_digital_stamp: Option<bool>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub subject_entity_type: PatchField<String>,
    #[serde(default)]
    #[schema(value_type = Option<Uuid>)]
    pub subject_entity_id: PatchField<Uuid>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub notes: PatchField<String>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct VoidOutgoingLetterInput {
    pub void_reason: String,
}
