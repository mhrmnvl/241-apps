use serde::de::Deserializer;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::{ImageRef, trim_text, validate_image_ref, validate_lines};
use service_kit::error::AppError;

#[derive(Debug, Clone, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct HeroSchoolPhoto {
    pub image: ImageRef,
    pub alt: String,
    pub caption: String,
}

#[derive(Debug, Clone, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct HeroStudyPhoto {
    pub image: ImageRef,
    pub alt: String,
    pub title: String,
    pub tag: String,
}

#[derive(Debug, Clone, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct HeroSection {
    pub eyebrow: String,
    pub title_lines: Vec<String>,
    pub description: String,
    pub register_label: String,
    pub guide_label: String,
    pub explore_label: String,
    pub photo_note_lines: Vec<String>,
    pub school_photo: HeroSchoolPhoto,
    pub study_photo: HeroStudyPhoto,
}

impl HeroSection {
    pub(super) fn normalize(mut self) -> Result<Self, AppError> {
        self.eyebrow = trim_text(&self.eyebrow, 100, "eyebrow")?;
        self.title_lines = validate_lines(self.title_lines, 3, 60, "titleLines")?;
        self.description = trim_text(&self.description, 300, "description")?;
        self.register_label = trim_text(&self.register_label, 40, "registerLabel")?;
        self.guide_label = trim_text(&self.guide_label, 40, "guideLabel")?;
        self.explore_label = trim_text(&self.explore_label, 80, "exploreLabel")?;
        self.photo_note_lines = validate_lines(self.photo_note_lines, 3, 40, "photoNoteLines")?;
        validate_image_ref(&self.school_photo.image, "schoolPhoto.image")?;
        self.school_photo.alt = trim_text(&self.school_photo.alt, 200, "schoolPhoto.alt")?;
        self.school_photo.caption =
            trim_text(&self.school_photo.caption, 120, "schoolPhoto.caption")?;
        validate_image_ref(&self.study_photo.image, "studyPhoto.image")?;
        self.study_photo.alt = trim_text(&self.study_photo.alt, 200, "studyPhoto.alt")?;
        self.study_photo.title = trim_text(&self.study_photo.title, 60, "studyPhoto.title")?;
        self.study_photo.tag = trim_text(&self.study_photo.tag, 40, "studyPhoto.tag")?;
        Ok(self)
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct LifePhoto {
    pub image: ImageRef,
    pub alt: String,
    pub title: String,
    pub caption: String,
}

#[derive(Debug, Clone, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct LifeSection {
    pub label: String,
    pub title_lines: Vec<String>,
    pub description: String,
    pub footnote: String,
    pub link_label: String,
    pub photos: Vec<LifePhoto>,
}

impl LifeSection {
    pub(super) fn normalize(mut self) -> Result<Self, AppError> {
        self.label = trim_text(&self.label, 80, "label")?;
        self.title_lines = validate_lines(self.title_lines, 3, 40, "titleLines")?;
        self.description = trim_text(&self.description, 300, "description")?;
        self.footnote = trim_text(&self.footnote, 100, "footnote")?;
        self.link_label = trim_text(&self.link_label, 40, "linkLabel")?;
        super::validate_len_bounds(self.photos.len(), 1, 12, "photos")?;
        for (idx, photo) in self.photos.iter_mut().enumerate() {
            validate_image_ref(&photo.image, &format!("photos.{idx}.image"))?;
            photo.alt = trim_text(&photo.alt, 200, &format!("photos.{idx}.alt"))?;
            photo.title = trim_text(&photo.title, 60, &format!("photos.{idx}.title"))?;
            photo.caption = trim_text(&photo.caption, 160, &format!("photos.{idx}.caption"))?;
        }
        Ok(self)
    }
}

pub(super) fn deserialize_required_nullable_string<'de, D>(
    deserializer: D,
) -> Result<Option<String>, D::Error>
where
    D: Deserializer<'de>,
{
    Option::<String>::deserialize(deserializer)
}

pub(super) fn deserialize_required_nullable_image<'de, D>(
    deserializer: D,
) -> Result<Option<ImageRef>, D::Error>
where
    D: Deserializer<'de>,
{
    let val = Option::<serde_json::Value>::deserialize(deserializer)?;
    let Some(v) = val else {
        return Ok(None);
    };
    let parsed: ImageRef = serde_json::from_value(v).map_err(serde::de::Error::custom)?;
    let _ = Uuid::nil();
    Ok(Some(parsed))
}
