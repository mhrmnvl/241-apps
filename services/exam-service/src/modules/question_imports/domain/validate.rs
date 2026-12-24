use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use platform_core::error::Refusal;
use regex::{Captures, Regex};

use crate::modules::question_imports::domain::{ParsedQuestion, SheetIdentity, TEMPLATE_VERSION};

static TAG_RE: OnceLock<Option<Regex>> = OnceLock::new();
static ENTITY_RE: OnceLock<Option<Regex>> = OnceLock::new();
static IMG_RE: OnceLock<Option<Regex>> = OnceLock::new();

pub(crate) fn parse_grade_level(raw: &str) -> Option<i32> {
    match raw.trim().to_ascii_uppercase().as_str() {
        "7" | "VII" => Some(7),
        "8" | "VIII" => Some(8),
        "9" | "IX" => Some(9),
        _ => None,
    }
}

pub(crate) fn identity_from_map(mut values: HashMap<String, String>) -> SheetIdentity {
    let version_raw = values.get("versi template").map_or("", String::as_str);
    let version = (!version_raw.is_empty() && version_raw.chars().all(|c| c.is_ascii_digit()))
        .then(|| version_raw.parse::<i32>().ok())
        .flatten();
    SheetIdentity {
        version,
        teacher_name: values.remove("nama guru").unwrap_or_default(),
        nik: values.remove("nik").unwrap_or_default(),
        subject_name: values.remove("mapel").unwrap_or_default(),
        grade_level: parse_grade_level(values.get("tingkat").map_or("", String::as_str)),
    }
}

pub(crate) fn validate_identity(
    identity: &SheetIdentity,
    target_subject: &str,
    target_grade: i32,
) -> Vec<Refusal> {
    let mut refusals = Vec::new();
    if identity.version != Some(TEMPLATE_VERSION) {
        refusals.push(Refusal::new("OLD_TEMPLATE"));
    }
    if identity.nik.trim().is_empty() {
        refusals.push(Refusal::new("FIELD_REQUIRED").with("field", "teacherNik"));
    }
    if identity.grade_level.is_none() {
        refusals.push(Refusal::new("FIELD_REQUIRED").with("field", "classroomGrade"));
    }
    let subject_matches =
        identity.subject_name.trim().to_lowercase() == target_subject.trim().to_lowercase();
    let grade_matches = identity.grade_level == Some(target_grade);
    if !subject_matches || (identity.grade_level.is_some() && !grade_matches) {
        let grade_label = identity
            .grade_level
            .map_or_else(|| "-".to_owned(), |g| g.to_string());
        refusals.push(
            Refusal::new("FILE_FOR_OTHER_PACKAGE")
                .with("fileSubject", identity.subject_name.trim())
                .with("fileGrade", grade_label)
                .with("packageSubject", target_subject)
                .with("packageGrade", target_grade),
        );
    }
    refusals
}

fn strip_tags(html: &str) -> String {
    let re = TAG_RE.get_or_init(|| Regex::new(r"<[^>]*>").ok());
    re.as_ref().map_or_else(
        || html.to_owned(),
        |r| r.replace_all(html, " ").into_owned(),
    )
}

fn normalise_text(html: &str) -> String {
    strip_tags(html)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

pub(crate) fn duplicate_rows(
    existing_body_html: &[String],
    questions: &[ParsedQuestion],
) -> Vec<usize> {
    let existing: HashSet<String> = existing_body_html
        .iter()
        .map(|h| normalise_text(h))
        .collect();
    questions
        .iter()
        .filter(|q| existing.contains(&normalise_text(&q.body_html)))
        .map(|q| q.row)
        .collect()
}

pub(crate) fn plain(html: &str) -> String {
    let without_tags = strip_tags(html);
    let entity_re = ENTITY_RE.get_or_init(|| Regex::new(r"&(?:amp|lt|gt|quot|#39);").ok());
    let decoded = entity_re.as_ref().map_or(without_tags.clone(), |re| {
        re.replace_all(&without_tags, |caps: &Captures<'_>| {
            match caps.get(0).map_or("", |m| m.as_str()) {
                "&amp;" => "&",
                "&lt;" => "<",
                "&gt;" => ">",
                "&quot;" => "\"",
                "&#39;" => "'",
                _ => "",
            }
        })
        .into_owned()
    });
    decoded.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub(crate) fn is_blank(html: &str) -> bool {
    let has_img = IMG_RE
        .get_or_init(|| Regex::new(r"<img\b").ok())
        .as_ref()
        .is_some_and(|re| re.is_match(html));
    !has_img && plain(html).is_empty()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::modules::question_imports::domain::TEMPLATE_VERSION;
    use crate::modules::questions::QuestionType;

    fn sample_identity() -> SheetIdentity {
        SheetIdentity {
            version: Some(TEMPLATE_VERSION),
            teacher_name: "Siti".to_owned(),
            nik: "1234567890".to_owned(),
            subject_name: "Matematika".to_owned(),
            grade_level: Some(8),
        }
    }

    #[test]
    fn parses_arabic_and_roman_grade_levels() {
        assert_eq!(parse_grade_level("7"), Some(7));
        assert_eq!(parse_grade_level("VII"), Some(7));
        assert_eq!(parse_grade_level(" 8 "), Some(8));
        assert_eq!(parse_grade_level("viii"), Some(8));
        assert_eq!(parse_grade_level("9"), Some(9));
        assert_eq!(parse_grade_level("IX"), Some(9));
        assert_eq!(parse_grade_level("X"), None);
        assert_eq!(parse_grade_level(""), None);
    }

    #[test]
    fn validates_template_version_nik_and_subject_grade_target() {
        let mut v1 = sample_identity();
        v1.version = Some(1);
        assert_eq!(
            validate_identity(&v1, "Matematika", 8),
            [Refusal::new("OLD_TEMPLATE")]
        );

        let mut ci = sample_identity();
        ci.subject_name = "matematika ".to_owned();
        assert_eq!(validate_identity(&ci, "Matematika", 8), []);

        assert_eq!(
            validate_identity(&sample_identity(), "IPA", 7),
            [Refusal::new("FILE_FOR_OTHER_PACKAGE")
                .with("fileSubject", "Matematika")
                .with("fileGrade", "8")
                .with("packageSubject", "IPA")
                .with("packageGrade", 7)]
        );

        let mut no_nik = sample_identity();
        no_nik.nik = String::new();
        assert_eq!(
            validate_identity(&no_nik, "Matematika", 8),
            [Refusal::new("FIELD_REQUIRED").with("field", "teacherNik")]
        );

        let mut no_grade = sample_identity();
        no_grade.grade_level = None;
        assert_eq!(
            validate_identity(&no_grade, "Matematika", 8),
            [Refusal::new("FIELD_REQUIRED").with("field", "classroomGrade")]
        );
    }

    #[test]
    fn detects_duplicate_rows_ignoring_tags_spacing_and_case() {
        let questions = vec![ParsedQuestion {
            row: 4,
            question_type: QuestionType::ShortAnswer,
            body_html: "<p dir=\"auto\">berapa hasil 2+3?</p>".to_owned(),
            content: json!({}),
            points: 1.0,
        }];
        assert_eq!(
            duplicate_rows(&["<p>Berapa  hasil 2+3?</p>".to_owned()], &questions),
            vec![4]
        );
        assert_eq!(plain("<p>a &amp; <strong>b</strong></p>"), "a & b");
        assert!(is_blank("<p>   </p>"));
        assert!(!is_blank("<p><img data-file-id=\"1\"></p>"));
    }
}
