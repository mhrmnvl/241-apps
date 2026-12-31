mod hero_life;
mod info_steps_faq;
mod stories_closing;

use std::collections::HashSet;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use service_kit::error::AppError;
use utoipa::ToSchema;
use uuid::Uuid;

use super::domain::LandingSectionKey;
pub(super) use hero_life::{HeroSection, LifeSection};
pub(super) use info_steps_faq::{FaqSection, InfoSection, StepsSection};
pub(super) use stories_closing::{ClosingSection, StoriesSection};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(untagged)]
pub(crate) enum ImageRef {
    Uploaded(ImageIdRef),
    BuiltIn(BuiltInSrcRef),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ImageIdRef {
    pub image_id: Uuid,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct BuiltInSrcRef {
    pub src: String,
}

fn is_valid_builtin_src(src: &str) -> bool {
    let Some(rest) = src.strip_prefix("/hero/") else {
        return false;
    };
    let Some(stem) = rest.strip_suffix(".webp") else {
        return false;
    };
    !stem.is_empty()
        && stem
            .bytes()
            .all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'-'))
}

pub(super) fn validate_image_ref(img: &ImageRef, field: &str) -> Result<(), AppError> {
    if let ImageRef::BuiltIn(BuiltInSrcRef { src }) = img
        && !is_valid_builtin_src(src)
    {
        return Err(AppError::bad_request("INVALID_CONTENT_IMAGE").with("path", field));
    }
    Ok(())
}

pub(super) fn trim_text(raw: &str, max_chars: usize, field: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::bad_request("CONTENT_REQUIRED").with("path", field));
    }
    if trimmed.chars().count() > max_chars {
        return Err(AppError::bad_request("CONTENT_TOO_LONG")
            .with("path", field)
            .with("max", max_chars));
    }
    Ok(trimmed.to_owned())
}

pub(super) fn trim_nullable(
    raw: Option<String>,
    max_chars: usize,
    field: &str,
) -> Result<Option<String>, AppError> {
    let Some(value) = raw else {
        return Ok(None);
    };
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    if trimmed.chars().count() > max_chars {
        return Err(AppError::bad_request("CONTENT_TOO_LONG")
            .with("path", field)
            .with("max", max_chars));
    }
    Ok(Some(trimmed.to_owned()))
}

pub(super) fn validate_len_bounds(
    len: usize,
    min: usize,
    max: usize,
    field: &str,
) -> Result<(), AppError> {
    if len < min || len > max {
        return Err(AppError::bad_request("CONTENT_COUNT_OUT_OF_RANGE")
            .with("path", field)
            .with("min", min)
            .with("max", max));
    }
    Ok(())
}

pub(super) fn validate_lines(
    lines: Vec<String>,
    max_lines: usize,
    max_chars: usize,
    field: &str,
) -> Result<Vec<String>, AppError> {
    validate_len_bounds(lines.len(), 1, max_lines, field)?;
    lines
        .into_iter()
        .enumerate()
        .map(|(idx, line)| trim_text(&line, max_chars, &format!("{field}.{idx}")))
        .collect()
}

fn parse_and_serialize<T: DeserializeOwned + Serialize>(
    content: Value,
    normalize: impl FnOnce(T) -> Result<T, AppError>,
) -> Result<Value, AppError> {
    let parsed: T = serde_json::from_value(content)
        .map_err(|err| AppError::bad_request("INVALID_CONTENT").with("detail", err.to_string()))?;
    let normalized = normalize(parsed)?;
    serde_json::to_value(normalized)
        .map_err(|err| AppError::internal(format!("landing section serialize error: {err}")))
}

pub(crate) fn parse_landing_section(
    key: LandingSectionKey,
    content: Value,
) -> Result<Value, AppError> {
    match key {
        LandingSectionKey::Hero => parse_and_serialize(content, HeroSection::normalize),
        LandingSectionKey::Life => parse_and_serialize(content, LifeSection::normalize),
        LandingSectionKey::Info => parse_and_serialize(content, InfoSection::normalize),
        LandingSectionKey::Steps => parse_and_serialize(content, StepsSection::normalize),
        LandingSectionKey::Faq => parse_and_serialize(content, FaqSection::normalize),
        LandingSectionKey::Stories => parse_and_serialize(content, StoriesSection::normalize),
        LandingSectionKey::Closing => parse_and_serialize(content, ClosingSection::normalize),
    }
}

pub(crate) fn is_readable_section(key: LandingSectionKey, content: &Value) -> bool {
    match key {
        LandingSectionKey::Hero => HeroSection::deserialize(content).is_ok(),
        LandingSectionKey::Life => LifeSection::deserialize(content).is_ok(),
        LandingSectionKey::Info => InfoSection::deserialize(content).is_ok(),
        LandingSectionKey::Steps => StepsSection::deserialize(content).is_ok(),
        LandingSectionKey::Faq => FaqSection::deserialize(content).is_ok(),
        LandingSectionKey::Stories => StoriesSection::deserialize(content).is_ok(),
        LandingSectionKey::Closing => ClosingSection::deserialize(content).is_ok(),
    }
}

pub(crate) fn collect_image_ids(document: &Value) -> Vec<Uuid> {
    let mut ids = Vec::new();
    let mut seen = HashSet::new();
    visit_value(document, &mut ids, &mut seen);
    ids
}

fn visit_value(value: &Value, ids: &mut Vec<Uuid>, seen: &mut HashSet<Uuid>) {
    match value {
        Value::Array(items) => {
            for item in items {
                visit_value(item, ids, seen);
            }
        }
        Value::Object(map) => {
            if let Some(Value::String(raw_id)) = map.get("imageId")
                && let Ok(parsed) = Uuid::parse_str(raw_id)
                && seen.insert(parsed)
            {
                ids.push(parsed);
            }
            for child in map.values() {
                visit_value(child, ids, seen);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    const IMG_UUID: &str = "3f1c1b7e-5a53-4c0e-9f6a-2d3b8f1a9c11";

    fn sample_hero() -> Value {
        json!({
            "eyebrow": "Penerimaan Siswa Baru · MTs Persis 241 Al-Ikhlash",
            "titleLines": ["Di sini, cerita", "barumu dimulai."],
            "description": "Kenali lingkungan belajarmu.",
            "registerLabel": "Mulai pendaftaran",
            "guideLabel": "Lihat cara mendaftar",
            "exploreLabel": "Mengenal lebih dekat",
            "photoNoteLines": ["Awal langkah.", "Banyak cerita."],
            "schoolPhoto": {
                "image": { "src": "/hero/baiat.webp" },
                "alt": "Siswa berbaris",
                "caption": "Bai'at siswa"
            },
            "studyPhoto": {
                "image": { "imageId": IMG_UUID },
                "alt": "Siswa menghafal",
                "title": "Tahfidz",
                "tag": "Program unggulan"
            }
        })
    }

    fn sample_life() -> Value {
        json!({
            "label": "Mengenal",
            "titleLines": ["Ada cerita", "di setiap sudutnya."],
            "description": "Lihat suasana.",
            "footnote": "Setiap perjalanan dimulai dengan mengenal.",
            "linkLabel": "Lihat jadwal",
            "photos": [{
                "image": { "src": "/hero/baiat.webp" },
                "alt": "Bai'at",
                "title": "Bai'at",
                "caption": "Upacara rutin."
            }]
        })
    }

    fn sample_info() -> Value {
        json!({
            "title": "Informasi PPDB",
            "description": "Poster.",
            "posters": [{ "image": { "imageId": IMG_UUID }, "alt": "Poster jadwal", "caption": null }]
        })
    }

    fn sample_steps() -> Value {
        json!({
            "title": "Tahapan pendaftaran",
            "description": "Lima langkah.",
            "items": [
                { "title": "Langkah 1", "description": "Isi." },
                { "title": "Langkah 2", "description": "Unggah." },
                { "title": "Langkah 3", "description": "Kirim." }
            ]
        })
    }

    fn sample_faq() -> Value {
        json!({
            "title": "Pertanyaan",
            "description": "Jawaban.",
            "items": [{ "question": "Bagaimana?", "answer": "Begini." }]
        })
    }

    fn sample_stories() -> Value {
        json!({
            "label": "Cerita",
            "title": "Dengar langsung",
            "description": "Kisah.",
            "items": [{
                "kind": "Cerita alumni",
                "quote": "Bagus.",
                "name": "Ani",
                "position": null,
                "tags": ["Alumni"],
                "photo": null
            }]
        })
    }

    fn sample_closing() -> Value {
        json!({
            "title": "Sampai bertemu.",
            "description": "Mulai dengan satu akun.",
            "registerLabel": "Mulai pendaftaran",
            "requirementsLabel": "Periksa persyaratan",
            "photo": { "image": { "src": "/hero/baiat.webp" }, "alt": "Orang tua siswa" }
        })
    }

    #[test]
    fn accepts_all_seven_sections_and_trims_whitespace_and_blank_nullables() -> TestResult {
        for (key, val) in [
            (LandingSectionKey::Hero, sample_hero()),
            (LandingSectionKey::Life, sample_life()),
            (LandingSectionKey::Info, sample_info()),
            (LandingSectionKey::Steps, sample_steps()),
            (LandingSectionKey::Faq, sample_faq()),
            (LandingSectionKey::Stories, sample_stories()),
            (LandingSectionKey::Closing, sample_closing()),
        ] {
            let parsed = parse_landing_section(key, val.clone())?;
            assert_eq!(parsed, val);
        }

        let trimmed = parse_landing_section(
            LandingSectionKey::Info,
            json!({
                "title": "  Informasi PPDB  ",
                "description": "  Poster  ",
                "posters": [{ "image": { "imageId": IMG_UUID }, "alt": " Poster ", "caption": "   " }]
            }),
        )?;
        assert_eq!(trimmed["title"], json!("Informasi PPDB"));
        assert_eq!(trimmed["posters"][0]["alt"], json!("Poster"));
        assert_eq!(trimmed["posters"][0]["caption"], Value::Null);
        Ok(())
    }

    #[test]
    fn rejects_unknown_fields_and_text_bounds() {
        assert!(LandingSectionKey::parse("footer").is_err());

        let mut hero_extra = sample_hero();
        hero_extra["extra"] = json!(true);
        assert!(parse_landing_section(LandingSectionKey::Hero, hero_extra).is_err());

        let mut hero_empty_btn = sample_hero();
        hero_empty_btn["registerLabel"] = json!("   ");
        let err = parse_landing_section(LandingSectionKey::Hero, hero_empty_btn)
            .err()
            .map_or_default(AppError::into_refusal);
        assert_eq!(err.data["path"], "registerLabel");

        let mut hero_long = sample_hero();
        hero_long["description"] = json!("x".repeat(301));
        assert!(parse_landing_section(LandingSectionKey::Hero, hero_long).is_err());

        let mut stories_extra = sample_stories();
        stories_extra["items"][0]["placeholder"] = json!(true);
        assert!(parse_landing_section(LandingSectionKey::Stories, stories_extra).is_err());

        assert!(parse_landing_section(LandingSectionKey::Faq, json!("text")).is_err());
    }

    #[test]
    fn rejects_array_bounds_and_bad_image_refs() {
        let mut hero_4_lines = sample_hero();
        hero_4_lines["titleLines"] = json!(["a", "b", "c", "d"]);
        assert!(parse_landing_section(LandingSectionKey::Hero, hero_4_lines).is_err());

        let mut life_13 = sample_life();
        let photo_item = life_13["photos"][0].clone();
        life_13["photos"] = json!(vec![photo_item; 13]);
        assert!(parse_landing_section(LandingSectionKey::Life, life_13).is_err());

        let mut info_11 = sample_info();
        let poster_item = info_11["posters"][0].clone();
        info_11["posters"] = json!(vec![poster_item; 11]);
        assert!(parse_landing_section(LandingSectionKey::Info, info_11).is_err());

        let mut steps_2 = sample_steps();
        steps_2["items"] = json!([
            { "title": "1", "description": "a" },
            { "title": "2", "description": "b" }
        ]);
        assert!(parse_landing_section(LandingSectionKey::Steps, steps_2).is_err());

        let mut faq_empty = sample_faq();
        faq_empty["items"] = json!([]);
        assert!(parse_landing_section(LandingSectionKey::Faq, faq_empty).is_err());

        let mut stories_4_tags = sample_stories();
        stories_4_tags["items"][0]["tags"] = json!(["a", "b", "c", "d"]);
        assert!(parse_landing_section(LandingSectionKey::Stories, stories_4_tags).is_err());

        for bad_img in [
            json!({ "src": "/etc/passwd" }),
            json!({ "src": "/hero/a.png" }),
            json!({ "src": "/hero/Upper.webp" }),
            json!({ "imageId": "not-uuid" }),
            json!({ "imageId": IMG_UUID, "src": "/hero/a.webp" }),
        ] {
            let mut closing = sample_closing();
            closing["photo"]["image"] = bad_img;
            assert!(parse_landing_section(LandingSectionKey::Closing, closing).is_err());
        }
    }

    #[test]
    fn collects_unique_image_ids_across_all_section_structures() -> TestResult {
        let u1 = Uuid::parse_str(IMG_UUID)?;
        let u2 = Uuid::new_v4();
        let u3 = Uuid::new_v4();
        let doc = json!({
            "schoolPhoto": { "image": { "src": "/hero/baiat.webp" } },
            "studyPhoto": { "image": { "imageId": u1 } },
            "photos": [
                { "image": { "imageId": u2 } },
                { "image": { "imageId": u1 } }
            ],
            "items": [
                { "photo": null },
                { "photo": { "imageId": u3 } }
            ]
        });
        let collected = collect_image_ids(&doc);
        assert_eq!(collected.len(), 3);
        let collected_set: HashSet<Uuid> = collected.into_iter().collect();
        assert_eq!(collected_set, HashSet::from([u1, u2, u3]));
        assert_eq!(collect_image_ids(&Value::Null), Vec::<Uuid>::new());
        Ok(())
    }
}
