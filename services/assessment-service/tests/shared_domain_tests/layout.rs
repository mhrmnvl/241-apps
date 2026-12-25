use std::collections::HashMap;

use crate::common::TestResult;
use assessment_service::shared::rapor_layout::{
    ArrangeableSubject, DEFAULT_CONDUCT_SCALE, SubjectPlacement, arrange_nilai_subjects,
    arrange_subjects, band_for_score, class_name_with_words, number_to_indonesian_words,
    phase_of_grade_level,
};
use assessment_service::shared::types::PredicateLetter;
use uuid::Uuid;

#[derive(Clone)]
struct SimpleSubject {
    id: Uuid,
    name: String,
}

impl ArrangeableSubject for SimpleSubject {
    fn subject_id(&self) -> Uuid {
        self.id
    }

    fn subject_name(&self) -> &str {
        &self.name
    }
}

#[test]
fn rapor_layout_words_and_scale_band() -> TestResult {
    let word_cases = [
        (0.0, "nol"),
        (10.0, "sepuluh"),
        (11.0, "sebelas"),
        (15.0, "lima belas"),
        (78.6, "tujuh puluh sembilan"),
        (100.0, "seratus"),
    ];
    for (val, expected) in word_cases {
        assert_eq!(number_to_indonesian_words(val)?, expected);
    }
    assert!(number_to_indonesian_words(-1.0).is_err());
    assert!(number_to_indonesian_words(101.0).is_err());
    assert!(number_to_indonesian_words(f64::NAN).is_err());

    let scale = &*DEFAULT_CONDUCT_SCALE;
    assert_eq!(band_for_score(90.0, scale).letter, PredicateLetter::A);
    assert_eq!(band_for_score(89.99, scale).letter, PredicateLetter::B);
    assert_eq!(band_for_score(70.0, scale).letter, PredicateLetter::C);
    assert_eq!(band_for_score(69.99, scale).letter, PredicateLetter::D);
    Ok(())
}

#[test]
fn rapor_layout_phase_and_class_name_with_words() {
    assert_eq!(phase_of_grade_level(None), None);
    assert_eq!(phase_of_grade_level(Some(2)), Some("A"));
    assert_eq!(phase_of_grade_level(Some(7)), Some("D"));
    assert_eq!(phase_of_grade_level(Some(10)), Some("E"));
    assert_eq!(phase_of_grade_level(Some(12)), Some("F"));

    assert_eq!(
        class_name_with_words(Some("VII"), Some(7)).as_deref(),
        Some("VII (Tujuh)")
    );
    assert_eq!(
        class_name_with_words(Some("VII"), None).as_deref(),
        Some("VII")
    );
    assert_eq!(class_name_with_words(None, Some(7)), None);
}

fn sub(name: &str) -> SimpleSubject {
    SimpleSubject {
        id: Uuid::new_v4(),
        name: name.to_owned(),
    }
}

fn entry_summary(
    entries: Vec<assessment_service::shared::rapor_layout::ArrangedEntry<SimpleSubject>>,
) -> Vec<(usize, Option<String>, Option<String>, String)> {
    entries
        .into_iter()
        .map(|e| (e.number, e.parent_label, e.letter, e.subject.name))
        .collect()
}

fn place(parent_label: Option<&str>, sort_order: i32) -> SubjectPlacement {
    SubjectPlacement {
        parent_label: parent_label.map(str::to_owned),
        sort_order,
    }
}

fn entry_row(
    num: usize,
    parent: Option<&str>,
    letter: Option<&str>,
    name: &str,
) -> (usize, Option<String>, Option<String>, String) {
    (
        num,
        parent.map(str::to_owned),
        letter.map(str::to_owned),
        name.to_owned(),
    )
}

#[test]
fn arrange_subjects_groups_and_prints_unplaced_alphabetically() {
    let tafsir = sub("Tafsir");
    let tajwid = sub("Tajwid");
    let fiqih = sub("Fiqih");
    let unplaced = sub("Zeta");
    let placements = HashMap::from([
        (tafsir.id, place(Some("Al-Quran"), 1)),
        (fiqih.id, place(Some("Syariah"), 2)),
        (tajwid.id, place(Some("Al-Quran"), 3)),
    ]);
    let summary = entry_summary(arrange_subjects(
        vec![unplaced, tajwid, fiqih, tafsir],
        &placements,
    ));
    assert_eq!(
        summary[0],
        entry_row(1, Some("Al-Quran"), Some("a"), "Tafsir")
    );
    assert_eq!(
        summary[1],
        entry_row(1, Some("Al-Quran"), Some("b"), "Tajwid")
    );
    assert_eq!(
        summary[2],
        entry_row(2, Some("Syariah"), Some("a"), "Fiqih")
    );
    assert_eq!(summary[3], entry_row(3, None, None, "Zeta"));
}

#[test]
fn arrange_nilai_subjects_normalizes_fiqih_and_groups_kepesantrenan() {
    let arranged = entry_summary(arrange_nilai_subjects(vec![
        sub("Nahwu"),
        sub("  Fiqih "),
        sub("Matematika"),
        sub("Tahfidz"),
    ]));
    assert_eq!(
        arranged[0],
        (
            1,
            Some("Pendidikan Agama Islam".to_owned()),
            Some("a".to_owned()),
            "  Fiqih ".to_owned()
        )
    );
    assert_eq!(arranged[1], (2, None, None, "Matematika".to_owned()));
    assert_eq!(
        arranged[2],
        (
            3,
            Some("Muatan Lokal".to_owned()),
            Some("a".to_owned()),
            "Tahfidz".to_owned()
        )
    );
    assert_eq!(
        arranged[3],
        (
            4,
            Some("Mapel Kepesantrenan".to_owned()),
            Some("a".to_owned()),
            "Nahwu".to_owned()
        )
    );
}
