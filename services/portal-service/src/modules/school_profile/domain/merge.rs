use serde_json::{Map, Value};

use super::defaults::default_editorial;
use super::editorial::validate_editorial;
use super::models::SchoolProfileEditorialDto;

fn overlay_object(base: &mut Map<String, Value>, patch: &Map<String, Value>, array_key: &str) {
    for (k, v) in patch {
        if k == array_key && !v.is_array() {
            continue;
        }
        base.insert(k.clone(), v.clone());
    }
}

pub(crate) fn merge_editorial_with_defaults(stored: Option<&Value>) -> SchoolProfileEditorialDto {
    let defaults = default_editorial();
    let Some(stored_obj) = stored.and_then(Value::as_object) else {
        return defaults;
    };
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
