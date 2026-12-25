use std::collections::BTreeMap;

use platform_core::error::AppError;

use crate::shared::types::CocurricularLevel;
use crate::shared::xlsx::zip_archive::XlsxError;

pub(super) const MAX_PACKAGE_BYTES: usize = 5 * 1024 * 1024;
pub(super) const MAX_UNPACKED_BYTES: usize = 30 * 1024 * 1024;
pub(super) const TAHFIZ_SUBJECT: &str = "Tahsin dan Tahfiz";

const RETREAT_PROGRAM: &str = "Daurah Santri";
const CLEANLINESS_PROGRAM: &str = "Pembiasaan Membersihkan Lingkungan Satuan Pendidikan";

pub(super) const SUBJECTS: [(&str, Option<&str>); 16] = [
    (TAHFIZ_SUBJECT, Some("Tahfidz")),
    ("Tafsir", Some("Tafsir Al-Qur'an")),
    ("Musthalah Hadis", Some("Mustholah Hadits")),
    ("Hadis Adab", None),
    ("Matan Hadis/Pilihan", Some("Hadits")),
    ("Tauhid", Some("Tauhid")),
    ("Akhlak", Some("Akidah Akhlak")),
    ("Fikih", Some("Fikih")),
    ("Ushul Fikih", Some("Ushul Fiqih")),
    ("Ilmu Faraid", Some("Syariah / Faroidh")),
    ("Sejarah Peradaban Islam", Some("Sejarah Kebudayaan Islam")),
    ("Lughah Arabiyah", Some("Bahasa Arab")),
    ("Ilmu Nahwu", Some("Nahwu")),
    ("Ilmu Sharaf", Some("Shorof")),
    ("Ilmu Balaghah", Some("Balaghoh")),
    ("Kepersisan", Some("Kejam'iyyahan")),
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct PersisReportSetting {
    pub subject_mapping: BTreeMap<String, Option<String>>,
    pub band_descriptions: BTreeMap<String, Vec<String>>,
    pub above_target_min: i32,
    pub on_target_min: i32,
}

impl Default for PersisReportSetting {
    fn default() -> Self {
        Self {
            subject_mapping: SUBJECTS
                .iter()
                .map(|(name, source)| ((*name).to_owned(), source.map(str::to_owned)))
                .collect(),
            band_descriptions: BTreeMap::new(),
            above_target_min: 85,
            on_target_min: 70,
        }
    }
}

impl PersisReportSetting {
    pub(super) fn source_subject(&self, persis_name: &str) -> Option<&str> {
        find_by_name(&self.subject_mapping, persis_name).and_then(|source| source.as_deref())
    }

    pub(super) fn descriptions(&self, persis_name: &str) -> Vec<String> {
        find_by_name(&self.band_descriptions, persis_name)
            .cloned()
            .unwrap_or_else(|| default_descriptions(persis_name))
    }
}

fn find_by_name<'a, T>(map: &'a BTreeMap<String, T>, name: &str) -> Option<&'a T> {
    map.iter()
        .find(|(key, _)| name_key(key) == name_key(name))
        .map(|(_, value)| value)
}

fn default_descriptions(subject: &str) -> Vec<String> {
    vec![
        format!("Belum memahami materi {subject}, perlu bimbingan lebih lanjut."),
        format!("Kurang memahami materi {subject}."),
        format!("Cukup memahami materi {subject}."),
        format!("Memahami materi {subject} dengan baik."),
        format!("Sangat memahami materi {subject}."),
    ]
}

pub(super) fn name_key(name: &str) -> String {
    name.trim().to_lowercase()
}

pub(super) fn class_key(name: &str) -> String {
    name.chars()
        .filter(char::is_ascii_alphanumeric)
        .collect::<String>()
        .to_ascii_uppercase()
}

pub(super) fn file_segment(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() || ch == '-' {
            out.push(ch);
        } else if !out.ends_with('_') {
            out.push('_');
        }
    }
    out
}

pub(super) fn program_category(
    program: &str,
    tahfiz_score: Option<i32>,
    level: Option<CocurricularLevel>,
    setting: &PersisReportSetting,
) -> Option<&'static str> {
    if name_key(program) == name_key(CLEANLINESS_PROGRAM) {
        return Some(match level {
            Some(CocurricularLevel::Sb) => "MT",
            Some(CocurricularLevel::B) => "ST",
            Some(CocurricularLevel::C | CocurricularLevel::K) => "BS",
            None => "BD",
        });
    }
    if name_key(program) != name_key(RETREAT_PROGRAM) {
        return Some("TB");
    }
    tahfiz_score.map(|score| {
        if score >= setting.above_target_min {
            "MT"
        } else if score >= setting.on_target_min {
            "ST"
        } else {
            "BS"
        }
    })
}

pub(super) fn not_a_package() -> AppError {
    AppError::bad_request("NOT_PERSIS_PACKAGE")
}

pub(super) fn package_error(err: XlsxError) -> AppError {
    match err {
        XlsxError::Invalid => not_a_package(),
        XlsxError::TooLarge => AppError::bad_request("UNCOMPRESSED_FILE_TOO_LARGE"),
        XlsxError::Write(reason) => AppError::internal(reason),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn categories_change_exactly_at_the_target_scores() {
        let setting = PersisReportSetting::default();
        let retreat = |score| program_category(" daurah santri ", score, None, &setting);
        assert_eq!(retreat(Some(85)), Some("MT"));
        assert_eq!(retreat(Some(84)), Some("ST"));
        assert_eq!(retreat(Some(70)), Some("ST"));
        assert_eq!(retreat(Some(69)), Some("BS"));
        assert_eq!(retreat(None), None);
    }

    #[test]
    fn cleanliness_follows_the_cocurricular_level() {
        let setting = PersisReportSetting::default();
        for (level, expected) in [
            (Some(CocurricularLevel::Sb), "MT"),
            (Some(CocurricularLevel::B), "ST"),
            (Some(CocurricularLevel::C), "BS"),
            (Some(CocurricularLevel::K), "BS"),
            (None, "BD"),
        ] {
            assert_eq!(
                program_category(CLEANLINESS_PROGRAM, Some(100), level, &setting),
                Some(expected)
            );
        }
    }

    #[test]
    fn class_names_match_without_separators() {
        assert_eq!(class_key("VII-A"), class_key("vii a"));
        assert_ne!(class_key("VII-A"), class_key("VII-B"));
        assert_eq!(file_segment("VII  A/1"), "VII_A_1");
    }
}
