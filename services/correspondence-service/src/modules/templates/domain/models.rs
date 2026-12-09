use chrono::{DateTime, Utc};
use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::categories::domain::{LetterLayoutType, TemplateEntitySource};
use crate::shared::decree::DecreeSections;

const DUPLICATE_SUFFIX: &str = " (Salinan)";
const MAX_TEMPLATE_NAME_CHARS: usize = 150;
const MAX_SEARCH_CHARS: usize = 150;

#[expect(
    clippy::struct_excessive_bools,
    reason = "Template display and status flags mirror the API contract and schema columns"
)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct LetterTemplate {
    pub id: Uuid,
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
    pub created_by_id: Option<Uuid>,
    pub updated_by_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Default)]
pub struct ListTemplatesFilter {
    pub category_id: Option<Uuid>,
    pub layout_type: Option<LetterLayoutType>,
    pub include_inactive: bool,
    pub search: Option<String>,
}

impl ListTemplatesFilter {
    pub fn normalize(mut self) -> Result<Self, AppError> {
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

pub fn build_duplicate_name(original: &str) -> String {
    let max_base = MAX_TEMPLATE_NAME_CHARS - DUPLICATE_SUFFIX.chars().count();
    let base: String = original.chars().take(max_base).collect();
    format!("{}{DUPLICATE_SUFFIX}", base.trim_end())
}
