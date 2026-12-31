use std::collections::HashSet;

use jiff::{SignedDuration, Timestamp};
use serde_json::Value;
use service_kit::error::AppError;
use uuid::Uuid;

use super::schemas::collect_image_ids;

pub(super) const UNUSED_IMAGE_MIN_AGE_HOURS: i64 = 24;

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize, utoipa::ToSchema,
)]
#[serde(rename_all = "lowercase")]
pub(crate) enum LandingSectionKey {
    Hero,
    Life,
    Info,
    Steps,
    Faq,
    Stories,
    Closing,
}

impl LandingSectionKey {
    pub(super) const fn as_str(self) -> &'static str {
        match self {
            Self::Hero => "hero",
            Self::Life => "life",
            Self::Info => "info",
            Self::Steps => "steps",
            Self::Faq => "faq",
            Self::Stories => "stories",
            Self::Closing => "closing",
        }
    }

    pub(super) fn parse(raw: &str) -> Result<Self, AppError> {
        match raw {
            "hero" => Ok(Self::Hero),
            "life" => Ok(Self::Life),
            "info" => Ok(Self::Info),
            "steps" => Ok(Self::Steps),
            "faq" => Ok(Self::Faq),
            "stories" => Ok(Self::Stories),
            "closing" => Ok(Self::Closing),
            _ => Err(AppError::bad_request("UNKNOWN_LANDING_SECTION")),
        }
    }
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize, utoipa::ToSchema,
)]
#[serde(rename_all = "lowercase")]
pub(crate) enum LandingImagePurpose {
    Poster,
    Photo,
}

impl LandingImagePurpose {
    pub(crate) fn parse(raw: &str) -> Result<Self, AppError> {
        match raw.trim() {
            "poster" => Ok(Self::Poster),
            "photo" => Ok(Self::Photo),
            _ => Err(AppError::bad_request("INVALID_REQUEST").with("field", "purpose")),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct LandingSectionRecord {
    pub key: String,
    pub published: Option<Value>,
    pub draft: Option<Value>,
    pub published_at: Option<Timestamp>,
    pub published_by_id: Option<Uuid>,
    pub draft_updated_at: Option<Timestamp>,
    pub draft_updated_by_id: Option<Uuid>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LandingImageRow {
    pub id: Uuid,
    pub file_key: String,
    pub mime_type: String,
    pub width: i32,
    pub height: i32,
    pub size_bytes: i32,
    pub created_at: Timestamp,
    pub created_by_id: Uuid,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LandingPublishedSections {
    pub hero: Option<Value>,
    pub life: Option<Value>,
    pub info: Option<Value>,
    pub steps: Option<Value>,
    pub faq: Option<Value>,
    pub stories: Option<Value>,
    pub closing: Option<Value>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LandingOverview {
    pub sections: LandingPublishedSections,
    pub has_unpublished_changes: bool,
    pub published_at: Option<Timestamp>,
}

pub(crate) fn image_storage_key(id: Uuid, extension: &str) -> String {
    format!("admission-landing/{id}.{extension}")
}

fn section_value(
    records: &[LandingSectionRecord],
    key: LandingSectionKey,
    prefer_draft: bool,
) -> Option<Value> {
    let record = records.iter().find(|r| r.key == key.as_str())?;
    if prefer_draft {
        record.draft.clone().or_else(|| record.published.clone())
    } else {
        record.published.clone()
    }
}

fn collect_sections(
    records: &[LandingSectionRecord],
    prefer_draft: bool,
) -> LandingPublishedSections {
    LandingPublishedSections {
        hero: section_value(records, LandingSectionKey::Hero, prefer_draft),
        life: section_value(records, LandingSectionKey::Life, prefer_draft),
        info: section_value(records, LandingSectionKey::Info, prefer_draft),
        steps: section_value(records, LandingSectionKey::Steps, prefer_draft),
        faq: section_value(records, LandingSectionKey::Faq, prefer_draft),
        stories: section_value(records, LandingSectionKey::Stories, prefer_draft),
        closing: section_value(records, LandingSectionKey::Closing, prefer_draft),
    }
}

pub(crate) fn published_sections(records: &[LandingSectionRecord]) -> LandingPublishedSections {
    collect_sections(records, false)
}

pub(crate) fn build_overview(records: &[LandingSectionRecord]) -> LandingOverview {
    let has_unpublished_changes = records.iter().any(|r| r.draft.is_some());
    let published_at = records.iter().filter_map(|r| r.published_at).max();
    LandingOverview {
        sections: collect_sections(records, true),
        has_unpublished_changes,
        published_at,
    }
}

pub(crate) fn find_unused_images(
    images: &[LandingImageRow],
    documents: &[&Value],
    now: Timestamp,
) -> Vec<Uuid> {
    let used: HashSet<Uuid> = documents
        .iter()
        .flat_map(|doc| collect_image_ids(doc))
        .collect();
    let cutoff = now - SignedDuration::from_hours(UNUSED_IMAGE_MIN_AGE_HOURS);
    images
        .iter()
        .filter(|img| !used.contains(&img.id) && img.created_at <= cutoff)
        .map(|img| img.id)
        .collect()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn mk_image(id: Uuid, created_at: Timestamp) -> LandingImageRow {
        LandingImageRow {
            id,
            file_key: format!("admission-landing/{id}.webp"),
            mime_type: "image/webp".to_owned(),
            width: 100,
            height: 100,
            size_bytes: 50,
            created_at,
            created_by_id: Uuid::new_v4(),
        }
    }

    #[test]
    fn builds_published_and_overview_with_fresh_defaults_and_draft_precedence() {
        let empty = published_sections(&[]);
        assert_eq!(empty.hero, None);
        assert_eq!(empty.closing, None);
        let empty_overview = build_overview(&[]);
        assert!(!empty_overview.has_unpublished_changes);
        assert_eq!(empty_overview.published_at, None);

        let ts1 = Timestamp::now() - SignedDuration::from_hours(2);
        let ts2 = Timestamp::now() - SignedDuration::from_hours(1);
        let records = vec![
            LandingSectionRecord {
                key: "closing".to_owned(),
                published: Some(json!({ "title": "Old" })),
                draft: Some(json!({ "title": "New" })),
                published_at: Some(ts1),
                published_by_id: None,
                draft_updated_at: None,
                draft_updated_by_id: None,
            },
            LandingSectionRecord {
                key: "faq".to_owned(),
                published: Some(json!({ "title": "FAQ" })),
                draft: None,
                published_at: Some(ts2),
                published_by_id: None,
                draft_updated_at: None,
                draft_updated_by_id: None,
            },
        ];
        let pub_view = published_sections(&records);
        assert_eq!(pub_view.closing, Some(json!({ "title": "Old" })));
        assert_eq!(pub_view.hero, None);

        let overview = build_overview(&records);
        assert!(overview.has_unpublished_changes);
        assert_eq!(overview.published_at, Some(ts2));
        assert_eq!(overview.sections.closing, Some(json!({ "title": "New" })));
        assert_eq!(overview.sections.faq, Some(json!({ "title": "FAQ" })));
    }

    #[test]
    fn finds_unused_images_respecting_24h_cutoff_boundary() {
        let now = Timestamp::now();
        let cutoff = now - SignedDuration::from_hours(24);
        let used_id = Uuid::new_v4();
        let exact_cutoff_id = Uuid::new_v4();
        let just_under_24h_id = Uuid::new_v4();
        let old_unused_id = Uuid::new_v4();

        let images = vec![
            mk_image(used_id, cutoff - SignedDuration::from_hours(5)),
            mk_image(exact_cutoff_id, cutoff),
            mk_image(just_under_24h_id, cutoff + SignedDuration::from_secs(1)),
            mk_image(old_unused_id, cutoff - SignedDuration::from_hours(1)),
        ];
        let doc = json!({ "photo": { "image": { "imageId": used_id } } });
        let unused = find_unused_images(&images, &[&doc], now);

        assert!(!unused.contains(&used_id));
        assert!(unused.contains(&exact_cutoff_id));
        assert!(!unused.contains(&just_under_24h_id));
        assert!(unused.contains(&old_unused_id));
    }
}
