use platform_core::patch::PatchField;
use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::categories::domain::{LetterLayoutType, TemplateEntitySource};
use crate::shared::decree::DecreeSections;

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateTemplateInput {
    pub category_id: Uuid,
    pub name: String,
    pub layout_type: LetterLayoutType,
    pub entity_source: Option<TemplateEntitySource>,
    pub default_subject: String,
    pub default_attachment_label: Option<String>,
    pub show_recipient_block: Option<bool>,
    pub default_recipient_html: Option<String>,
    pub show_basmalah: Option<bool>,
    pub show_hijri_date: Option<bool>,
    pub show_closing_motto: Option<bool>,
    pub body_html: Option<String>,
    pub decree_sections: Option<DecreeSections>,
    pub has_appendix: Option<bool>,
    pub appendix_title: Option<String>,
    pub appendix_html: Option<String>,
    pub is_active: Option<bool>,
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "Validated template creation mirrors the six boolean columns in letter_templates"
)]
#[derive(Debug, Clone)]
pub(crate) struct ValidatedCreateTemplate {
    pub category_id: Uuid,
    pub name: String,
    pub layout_type: LetterLayoutType,
    pub entity_source: TemplateEntitySource,
    pub default_subject: String,
    pub default_attachment_label: String,
    pub show_recipient_block: bool,
    pub default_recipient_html: Option<String>,
    pub show_basmalah: bool,
    pub show_hijri_date: bool,
    pub show_closing_motto: bool,
    pub body_html: String,
    pub decree_sections: Option<DecreeSections>,
    pub has_appendix: bool,
    pub appendix_title: Option<String>,
    pub appendix_html: Option<String>,
    pub is_active: bool,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateTemplateInput {
    pub category_id: Option<Uuid>,
    pub name: Option<String>,
    pub layout_type: Option<LetterLayoutType>,
    pub entity_source: Option<TemplateEntitySource>,
    pub default_subject: Option<String>,
    pub default_attachment_label: Option<String>,
    pub show_recipient_block: Option<bool>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub default_recipient_html: PatchField<String>,
    pub show_basmalah: Option<bool>,
    pub show_hijri_date: Option<bool>,
    pub show_closing_motto: Option<bool>,
    pub body_html: Option<String>,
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
    pub is_active: Option<bool>,
}
