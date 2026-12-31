use serde::{Deserialize, Serialize};
use service_kit::error::AppError;
use utoipa::ToSchema;

use super::hero_life::{deserialize_required_nullable_image, deserialize_required_nullable_string};
use super::{ImageRef, trim_nullable, trim_text, validate_image_ref, validate_len_bounds};

#[derive(Debug, Clone, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct StoryItem {
    pub kind: String,
    pub quote: String,
    pub name: String,
    #[serde(deserialize_with = "deserialize_required_nullable_string")]
    pub position: Option<String>,
    pub tags: Vec<String>,
    #[serde(deserialize_with = "deserialize_required_nullable_image")]
    pub photo: Option<ImageRef>,
}

#[derive(Debug, Clone, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct StoriesSection {
    pub label: String,
    pub title: String,
    pub description: String,
    pub items: Vec<StoryItem>,
}

impl StoriesSection {
    pub(super) fn normalize(mut self) -> Result<Self, AppError> {
        self.label = trim_text(&self.label, 80, "label")?;
        self.title = trim_text(&self.title, 80, "title")?;
        self.description = trim_text(&self.description, 250, "description")?;
        validate_len_bounds(self.items.len(), 0, 8, "items")?;
        for (idx, item) in self.items.iter_mut().enumerate() {
            normalize_story_item(idx, item)?;
        }
        Ok(self)
    }
}

fn normalize_story_item(idx: usize, item: &mut StoryItem) -> Result<(), AppError> {
    item.kind = trim_text(&item.kind, 40, &format!("items.{idx}.kind"))?;
    item.quote = trim_text(&item.quote, 500, &format!("items.{idx}.quote"))?;
    item.name = trim_text(&item.name, 60, &format!("items.{idx}.name"))?;
    item.position = trim_nullable(item.position.take(), 80, &format!("items.{idx}.position"))?;
    validate_len_bounds(item.tags.len(), 0, 3, &format!("items.{idx}.tags"))?;
    for (t_idx, tag) in item.tags.iter_mut().enumerate() {
        *tag = trim_text(tag, 60, &format!("items.{idx}.tags.{t_idx}"))?;
    }
    if let Some(ref photo) = item.photo {
        validate_image_ref(photo, &format!("items.{idx}.photo"))?;
    }
    Ok(())
}

#[derive(Debug, Clone, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ClosingPhoto {
    pub image: ImageRef,
    pub alt: String,
}

#[derive(Debug, Clone, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ClosingSection {
    pub title: String,
    pub description: String,
    pub register_label: String,
    pub requirements_label: String,
    pub photo: ClosingPhoto,
}

impl ClosingSection {
    pub(super) fn normalize(mut self) -> Result<Self, AppError> {
        self.title = trim_text(&self.title, 100, "title")?;
        self.description = trim_text(&self.description, 250, "description")?;
        self.register_label = trim_text(&self.register_label, 40, "registerLabel")?;
        self.requirements_label = trim_text(&self.requirements_label, 60, "requirementsLabel")?;
        validate_image_ref(&self.photo.image, "photo.image")?;
        self.photo.alt = trim_text(&self.photo.alt, 200, "photo.alt")?;
        Ok(self)
    }
}
