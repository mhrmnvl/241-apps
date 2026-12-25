use std::cmp::Ordering;

use platform_core::error::{AppError, Refusal};
use platform_core::patch::PatchField;
use platform_core::text::{
    class_cmp, grade_level, natural_cmp, optional_text, patch_text, uri_encode,
};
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

#[test]
fn numbers_inside_a_text_sort_by_value() {
    for (left, right) in [
        ("VII-2", "VII-10"),
        ("vii-2", "VII-10"),
        ("ahmad", "Budi"),
        ("VII", "VII-1"),
        ("7", "07"),
        ("", "a"),
    ] {
        assert_eq!(natural_cmp(left, right), Ordering::Less, "{left} {right}");
        assert_eq!(natural_cmp(right, left), Ordering::Greater);
        assert_eq!(natural_cmp(left, left), Ordering::Equal);
    }
}

#[test]
fn classes_sort_by_grade_level_first() {
    let mut classes = [
        "Tahfidz", "VIII-A", "IX-B", "VII-10", "", "VII-2", "IX-A", "7-3", "Kelas 10",
    ];
    classes.sort_by(|left, right| class_cmp(left, right));
    assert_eq!(
        classes,
        [
            "7-3", "VII-2", "VII-10", "VIII-A", "IX-A", "IX-B", "Kelas 10", "", "Tahfidz",
        ]
    );
}

#[test]
fn a_grade_reads_the_same_in_numbers_and_roman_numerals() {
    for name in ["7", "Kelas 7", "VII", "kelas vii", "VII-A", "VII A", "7B"] {
        assert_eq!(grade_level(name), Some(7), "{name}");
    }
    for (name, level) in [("VIII-10", 8), ("IX", 9), ("Kelas X", 10), ("XII IPA", 12)] {
        assert_eq!(grade_level(name), Some(level), "{name}");
    }
    for name in ["", "Tahfidz", "Civil"] {
        assert_eq!(grade_level(name), None, "{name}");
    }
}

#[test]
fn a_query_value_keeps_only_safe_characters() {
    assert_eq!(
        uri_encode("Budi & Åni/2-_.~"),
        "Budi%20%26%20%C3%85ni%2F2-_.~"
    );
}
