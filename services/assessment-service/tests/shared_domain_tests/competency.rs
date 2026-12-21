use crate::helpers::{assessed, subject_input};
use assessment_service::shared::grading::{ScoredAssessment, competency_text};
use assessment_service::shared::types::AssessmentType;
use uuid::Uuid;

fn topic_item(
    assessment_type: AssessmentType,
    name: &str,
    material: Option<&str>,
    score: f64,
) -> ScoredAssessment {
    ScoredAssessment {
        name: name.to_owned(),
        material: material.map(str::to_owned),
        ..assessed(assessment_type, score, 100.0, 1.0)
    }
}

#[test]
fn competency_text_falls_back_to_non_exam_names_and_skips_exam_only() {
    let mut fallback = subject_input(Uuid::new_v4());
    fallback.assessments = vec![
        topic_item(
            AssessmentType::Daily,
            "Mind Map Cabang Ilmu Sains",
            Some("   "),
            92.0,
        ),
        topic_item(
            AssessmentType::Practical,
            "Praktikum Pengukuran",
            None,
            65.0,
        ),
        topic_item(
            AssessmentType::Final,
            "Asesmen Sumatif Akhir Semester",
            None,
            100.0,
        ),
    ];
    assert_eq!(
        competency_text(&fallback, 78.0).as_deref(),
        Some(
            "Menunjukkan penguasaan yang baik dalam Mind Map Cabang Ilmu Sains, perlu ditingkatkan dalam Praktikum Pengukuran"
        )
    );

    let mut exam_only = subject_input(Uuid::new_v4());
    exam_only.assessments = vec![
        topic_item(
            AssessmentType::Midterm,
            "Asesmen Sumatif Tengah Semester",
            None,
            85.0,
        ),
        topic_item(
            AssessmentType::Final,
            "Asesmen Sumatif Akhir Semester",
            Some(""),
            88.0,
        ),
    ];
    assert_eq!(competency_text(&exam_only, 87.0), None);
}

#[test]
fn competency_text_prefers_material_when_mixed_and_joins_passed_topics() {
    let mut mixed = subject_input(Uuid::new_v4());
    mixed.assessments = vec![
        topic_item(AssessmentType::Daily, "SUM 2", None, 95.0),
        topic_item(
            AssessmentType::Daily,
            "pohon waris",
            Some("nama ahli waris"),
            80.0,
        ),
    ];
    assert_eq!(
        competency_text(&mixed, 88.0).as_deref(),
        Some("Menunjukkan penguasaan yang sangat baik dalam nama ahli waris")
    );

    let mut two_passed = subject_input(Uuid::new_v4());
    two_passed.assessments = vec![
        topic_item(
            AssessmentType::Daily,
            "Literasi Digital",
            Some("Literasi Digital"),
            95.0,
        ),
        topic_item(
            AssessmentType::Daily,
            "Pemrograman Python Dasar",
            Some("Pemrograman Python Dasar"),
            90.0,
        ),
    ];
    assert_eq!(
        competency_text(&two_passed, 93.0).as_deref(),
        Some(
            "Menunjukkan penguasaan yang sangat baik dalam Literasi Digital dan Pemrograman Python Dasar"
        )
    );
}

#[test]
fn competency_text_caps_unique_strong_and_weak_topics_at_three() {
    let mut capped = subject_input(Uuid::new_v4());
    capped.assessments = vec![
        topic_item(AssessmentType::Daily, "1", Some("Aljabar"), 98.0),
        topic_item(AssessmentType::Daily, "2", Some("aljabar"), 96.0),
        topic_item(AssessmentType::Daily, "3", Some("Geometri"), 92.0),
        topic_item(AssessmentType::Daily, "4", Some("Statistika"), 88.0),
        topic_item(AssessmentType::Daily, "5", Some("Peluang"), 82.0),
        topic_item(AssessmentType::Daily, "6", Some("Himpunan"), 70.0),
        topic_item(AssessmentType::Daily, "7", Some("Fungsi"), 65.0),
        topic_item(AssessmentType::Daily, "8", Some("Trigonometri"), 55.0),
        topic_item(AssessmentType::Daily, "9", Some("Logaritma"), 45.0),
    ];
    assert_eq!(
        competency_text(&capped, 74.0).as_deref(),
        Some(
            "Menunjukkan penguasaan yang baik dalam Aljabar, Geometri, dan Statistika, perlu ditingkatkan dalam Logaritma, Trigonometri, dan Fungsi"
        )
    );

    let mut all_below = subject_input(Uuid::new_v4());
    all_below.assessments = vec![
        topic_item(AssessmentType::Daily, "1", Some("Aljabar"), 70.0),
        topic_item(AssessmentType::Daily, "2", Some("Geometri"), 60.0),
        topic_item(AssessmentType::Daily, "3", Some("Peluang"), 50.0),
    ];
    assert_eq!(
        competency_text(&all_below, 60.0).as_deref(),
        Some(
            "Menunjukkan penguasaan yang cukup dalam Aljabar, perlu ditingkatkan dalam Peluang dan Geometri"
        )
    );
}
