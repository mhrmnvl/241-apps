use serde::{Deserialize, Serialize};
use service_kit::error::AppError;
use utoipa::ToSchema;

use super::hero_life::deserialize_required_nullable_string;
use super::{ImageRef, trim_nullable, trim_text, validate_image_ref, validate_len_bounds};

#[derive(Debug, Clone, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct InfoPoster {
    pub image: ImageRef,
    pub alt: String,
    #[serde(deserialize_with = "deserialize_required_nullable_string")]
    pub caption: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct InfoSection {
    pub title: String,
    pub description: String,
    pub posters: Vec<InfoPoster>,
}

impl InfoSection {
    pub(super) fn normalize(mut self) -> Result<Self, AppError> {
        self.title = trim_text(&self.title, 80, "title")?;
        self.description = trim_text(&self.description, 300, "description")?;
        validate_len_bounds(self.posters.len(), 0, 10, "posters")?;
        for (idx, poster) in self.posters.iter_mut().enumerate() {
            validate_image_ref(&poster.image, &format!("posters.{idx}.image"))?;
            poster.alt = trim_text(&poster.alt, 200, &format!("posters.{idx}.alt"))?;
            poster.caption = trim_nullable(
                poster.caption.take(),
                120,
                &format!("posters.{idx}.caption"),
            )?;
        }
        Ok(self)
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct StepItem {
    pub title: String,
    pub description: String,
}

#[derive(Debug, Clone, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct StepsSection {
    pub title: String,
    pub description: String,
    pub items: Vec<StepItem>,
}

impl StepsSection {
    pub(super) fn normalize(mut self) -> Result<Self, AppError> {
        self.title = trim_text(&self.title, 80, "title")?;
        self.description = trim_text(&self.description, 300, "description")?;
        validate_len_bounds(self.items.len(), 3, 5, "items")?;
        for (idx, item) in self.items.iter_mut().enumerate() {
            item.title = trim_text(&item.title, 60, &format!("items.{idx}.title"))?;
            item.description =
                trim_text(&item.description, 200, &format!("items.{idx}.description"))?;
        }
        Ok(self)
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct FaqItem {
    pub question: String,
    pub answer: String,
}

#[derive(Debug, Clone, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct FaqSection {
    pub title: String,
    pub description: String,
    pub items: Vec<FaqItem>,
}

impl FaqSection {
    pub(super) fn normalize(mut self) -> Result<Self, AppError> {
        self.title = trim_text(&self.title, 80, "title")?;
        self.description = trim_text(&self.description, 200, "description")?;
        validate_len_bounds(self.items.len(), 1, 15, "items")?;
        for (idx, item) in self.items.iter_mut().enumerate() {
            item.question = trim_text(&item.question, 150, &format!("items.{idx}.question"))?;
            item.answer = trim_text(&item.answer, 600, &format!("items.{idx}.answer"))?;
        }
        Ok(self)
    }
}
