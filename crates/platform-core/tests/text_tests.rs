use platform_core::error::{AppError, Refusal};
use platform_core::patch::PatchField;
use platform_core::text::{optional_text, patch_text};
use serde_json::json;

fn assert_too_long(err: Option<AppError>) {
    let refusal = err.map_or_else(Refusal::default, AppError::into_refusal);
    assert_eq!(refusal.code, "FIELD_TOO_LONG");
    assert_eq!(json!(refusal.data), json!({ "field": "city", "max": 3 }));
}

#[test]
fn optional_text_trims_and_drops_empty_text() {
    let read = |raw: Option<&str>| optional_text(raw.map(ToOwned::to_owned), "city", 3).ok();
    assert_eq!(read(None), Some(None));
    assert_eq!(read(Some("  ")), Some(None));
    assert_eq!(read(Some(" éab ")), Some(Some("éab".to_owned())));
}

#[test]
fn optional_text_refuses_long_text() {
    assert_too_long(optional_text(Some("abcd".to_owned()), "city", 3).err());
}

#[test]
fn patch_text_trims_and_clears_empty_text() {
    let read = |patch: PatchField<String>| patch_text(patch, "city", 3).ok();
    let set = |raw: &str| PatchField::Set(raw.to_owned());
    assert_eq!(read(PatchField::Unchanged), Some(PatchField::Unchanged));
    assert_eq!(read(set("  ")), Some(PatchField::Clear));
    assert_eq!(read(set(" éab ")), Some(set("éab")));
}

#[test]
fn patch_text_refuses_long_text() {
    assert_too_long(patch_text(PatchField::Set("abcd".to_owned()), "city", 3).err());
}
