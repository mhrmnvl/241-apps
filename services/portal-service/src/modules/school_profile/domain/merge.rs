use serde::de::DeserializeOwned;
use serde_json::{Map, Value};
use service_kit::error::AppError;

use super::day_activities::validate_day_activities;
use super::defaults::default_editorial;
use super::downloads::validate_downloads;
use super::editorial::validate_editorial;
use super::facilities::validate_facilities;
use super::guides::{validate_pillars, validate_safety_guides, validate_support_ways};
use super::models::SchoolProfileEditorialDto;
use super::school_life::{
    validate_graduates, validate_letters, validate_milestones, validate_organizations,
};
use super::structure::validate_structure;
use super::uniforms::validate_uniforms;
use super::visits::{validate_video, validate_visit};

fn overlay_object(base: &mut Map<String, Value>, patch: &Map<String, Value>, array_key: &str) {
    for (k, v) in patch {
        if k == array_key && !v.is_array() {
            continue;
        }
        base.insert(k.clone(), v.clone());
    }
}

fn read_or_empty<T: DeserializeOwned + Default>(
    stored: &Map<String, Value>,
    key: &str,
    validate: fn(T) -> Result<T, AppError>,
) -> T {
    let Some(value) = stored.get(key) else {
        return T::default();
    };
    serde_json::from_value(value.clone())
        .map_err(|err| err.to_string())
        .and_then(|parsed| validate(parsed).map_err(|err| err.to_string()))
        .unwrap_or_else(|reason| {
            tracing::warn!(key, reason, "ignored a broken part of the school profile");
            T::default()
        })
}

pub(super) fn merge_public_editorial(stored: Option<&Value>) -> SchoolProfileEditorialDto {
    let mut defaults = default_editorial();
    defaults.hero.slides.clear();
    merge_editorial(stored, defaults)
}

pub(crate) fn merge_editorial_with_defaults(stored: Option<&Value>) -> SchoolProfileEditorialDto {
    merge_editorial(stored, default_editorial())
}

fn merge_editorial(
    stored: Option<&Value>,
    defaults: SchoolProfileEditorialDto,
) -> SchoolProfileEditorialDto {
    let Some(stored_obj) = stored.and_then(Value::as_object) else {
        return defaults;
    };
    SchoolProfileEditorialDto {
        structure: read_or_empty(stored_obj, "structure", validate_structure),
        downloads: read_or_empty(stored_obj, "downloads", validate_downloads),
        organizations: read_or_empty(stored_obj, "organizations", validate_organizations),
        milestones: read_or_empty(stored_obj, "milestones", validate_milestones),
        graduates: read_or_empty(stored_obj, "graduates", validate_graduates),
        day_activities: read_or_empty(stored_obj, "dayActivities", validate_day_activities),
        letters: read_or_empty(stored_obj, "letters", validate_letters),
        facilities: read_or_empty(stored_obj, "facilities", validate_facilities),
        uniforms: read_or_empty(stored_obj, "uniforms", validate_uniforms),
        video: read_or_empty(stored_obj, "video", validate_video),
        visit: read_or_empty(stored_obj, "visit", validate_visit),
        pillars: read_or_empty(stored_obj, "pillars", validate_pillars),
        support_ways: read_or_empty(stored_obj, "supportWays", validate_support_ways),
        safety_guides: read_or_empty(stored_obj, "safetyGuides", validate_safety_guides),
        ..merge_texts_with_defaults(stored_obj, defaults)
    }
}

fn merge_texts_with_defaults(
    stored_obj: &Map<String, Value>,
    defaults: SchoolProfileEditorialDto,
) -> SchoolProfileEditorialDto {
    let Ok(mut candidate) = serde_json::to_value(&defaults) else {
        return defaults;
    };
    let Some(root) = candidate.as_object_mut() else {
        return defaults;
    };
    if let Some(patch_hero) = stored_obj.get("hero").and_then(Value::as_object)
        && let Some(base_hero) = root.get_mut("hero").and_then(Value::as_object_mut)
    {
        overlay_object(base_hero, patch_hero, "slides");
    }
    if let Some(patch_about) = stored_obj.get("about").and_then(Value::as_object)
        && let Some(base_about) = root.get_mut("about").and_then(Value::as_object_mut)
    {
        overlay_object(base_about, patch_about, "missions");
    }
    if let Some(highlights) = stored_obj.get("highlights").filter(|v| v.is_array()) {
        root.insert("highlights".to_owned(), highlights.clone());
    }
    if let Some(pills) = stored_obj.get("gravityPills").filter(|v| v.is_array()) {
        root.insert("gravityPills".to_owned(), pills.clone());
    }
    serde_json::from_value::<SchoolProfileEditorialDto>(candidate)
        .ok()
        .and_then(|parsed| validate_editorial(parsed).ok())
        .unwrap_or(defaults)
}
