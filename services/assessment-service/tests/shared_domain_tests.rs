mod common;

use std::collections::{HashMap, HashSet};
use std::time::Duration;

use assessment_service::platform::academic_lookup::{HttpAcademicLookup, TeachingAssignmentDetail};
use assessment_service::platform::hr_lookup::HttpHrLookup;
use assessment_service::platform::profile_lookup::HttpProfileLookup;
use assessment_service::shared::exam_sync::{
    ExamItemCandidate, ExamPeriod, ExamSyncInput, find_exam_item, rapor_item_name_of,
    rapor_item_type_of, sync_exam_score_to_assessment,
};
use assessment_service::shared::grading::{
    AssessedItem, FinalWeights, ReportCardAssessmentItem, ReportCardClassroomRef,
    ReportCardScoreRow, ReportCardSubjectRef, ReportCardTeachingAssignment, ScoredAssessment,
    SubjectGradeInput, SubmissionWeight, SumatifLayout, calculate_subject_grades,
    calculate_subject_score, calculate_total_average, class_averages, competency_text,
    competition_rank, final_weights_of, group_scores_by_subject, is_type_weighted, predicate_for,
    rdm_parts, round_half_up, sumatif_of, sumatif_plan_of, to_rdm_item_value, to_rdm_value,
};
use assessment_service::shared::grading_query::{
    AttendanceStatusCounts, find_assignment_ids_for_enrollment, find_latest_submissions,
    find_live_scores_for_report_card, find_submitted_scores_for_report_card,
    get_attendance_status_counts, resolve_passing_scores_for_rows,
};
use assessment_service::shared::rapor_layout::{
    ArrangeableSubject, DEFAULT_CONDUCT_SCALE, SubjectPlacement, arrange_nilai_subjects,
    arrange_subjects, band_for_score, class_name_with_words, number_to_indonesian_words,
    phase_of_grade_level,
};
use assessment_service::shared::signers::{
    DEFAULT_PASSING_SCORE, resolve_default_passing_score, resolve_homeroom_semester,
    resolve_print_school_header, resolve_signers,
};
use assessment_service::shared::submission_rows::{
    ScoreSubmissionRecord, SubmittedItemSnapshot, SubmittedScoreRow, to_report_card_rows,
    to_submitted_rows,
};
use assessment_service::shared::types::{
    AssessmentType, PredicateLetter, PrintSchoolHeader, SignerDto, SignersDto,
};
use assessment_service::shared::unsent_scores::has_unsent_scores;
use common::{PROVISIONING_TOKEN as TOKEN, TestResult, make_service_client as make_client};
use jiff::Timestamp;
use reqwest::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;
use wiremock::matchers::{header, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn approx(actual: f64, expected: f64) {
    assert!((actual - expected).abs() < 1e-6, "{actual} != {expected}");
}

fn assessed(
    assessment_type: AssessmentType,
    score: f64,
    max_score: f64,
    weight: f64,
) -> ScoredAssessment {
    ScoredAssessment {
        item_id: Uuid::new_v4(),
        name: format!("{assessment_type:?}"),
        assessment_type,
        item_weight: weight,
        max_score,
        score,
        material: None,
    }
}

fn subject_input(subject_id: Uuid) -> SubjectGradeInput {
    SubjectGradeInput {
        subject_id,
        subject_code: Some("MTK".to_owned()),
        subject_name: "Matematika".to_owned(),
        passing_score: 75,
        type_weights: HashMap::from([
            (AssessmentType::Daily, 40.0),
            (AssessmentType::Midterm, 30.0),
            (AssessmentType::Final, 30.0),
        ]),
        assessed_items: Vec::new(),
        assessments: Vec::new(),
        manual_score: None,
    }
}

fn sample_score_row(
    enrollment_id: Uuid,
    assignment: ReportCardTeachingAssignment,
    score: Option<f64>,
    is_final_override: bool,
) -> ReportCardScoreRow {
    ReportCardScoreRow {
        id: Uuid::new_v4().to_string(),
        enrollment_id,
        assessment_item_id: Uuid::new_v4(),
        score,
        original_score: score,
        adjusted: false,
        note: None,
        assessment_item: ReportCardAssessmentItem {
            id: Uuid::new_v4(),
            name: "Item".to_owned(),
            assessment_type: AssessmentType::Daily,
            weight: 1.0,
            max_score: 100.0,
            is_final_override,
            material: None,
            teaching_assignment: assignment,
        },
    }
}

fn sample_assignment(ta_id: Uuid, sub_id: Uuid) -> ReportCardTeachingAssignment {
    ReportCardTeachingAssignment {
        id: ta_id,
        passing_score: None,
        subject: ReportCardSubjectRef {
            id: sub_id,
            name: "Fikih".to_owned(),
            code: Some("FKH".to_owned()),
        },
        classroom: ReportCardClassroomRef {
            grade_id: Uuid::new_v4(),
            academic_year_id: Uuid::new_v4(),
        },
        assessment_weights: vec![SubmissionWeight {
            assessment_type: AssessmentType::Daily,
            weight: 100.0,
        }],
        assessed_items: vec![AssessedItem {
            id: Uuid::new_v4(),
            name: "UH 1".to_owned(),
            assessment_type: AssessmentType::Daily,
            max_score: 100.0,
        }],
    }
}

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
fn predicate_for_respects_boundaries_and_clamping() {
    let cases = [
        (75, 100.0, PredicateLetter::A, "Sangat Baik", true),
        (75, 91.67, PredicateLetter::A, "Sangat Baik", true),
        (75, 91.66, PredicateLetter::B, "Baik", true),
        (75, 83.34, PredicateLetter::B, "Baik", true),
        (75, 83.33, PredicateLetter::C, "Cukup", true),
        (75, 75.0, PredicateLetter::C, "Cukup", true),
        (75, 74.99, PredicateLetter::D, "Kurang", false),
        (75, 0.0, PredicateLetter::D, "Kurang", false),
        (0, 0.0, PredicateLetter::C, "Cukup", true),
        (0, 50.0, PredicateLetter::B, "Baik", true),
        (100, 100.0, PredicateLetter::A, "Sangat Baik", true),
        (100, 99.0, PredicateLetter::D, "Kurang", false),
        (-10, 50.0, PredicateLetter::B, "Baik", true),
        (150, 50.0, PredicateLetter::D, "Kurang", false),
    ];
    for (kkm, score, letter, desc, complete) in cases {
        let out = predicate_for(score, kkm);
        assert_eq!(out.predicate, letter);
        assert_eq!(out.description, desc);
        assert_eq!(out.is_complete, complete);
    }
}

#[test]
fn grading_weighted_unweighted_missing_and_manual_override() -> TestResult {
    let sid = Uuid::new_v4();
    let mut weighted = subject_input(sid);
    weighted.assessments = vec![
        assessed(AssessmentType::Daily, 20.0, 25.0, 1.0),
        assessed(AssessmentType::Midterm, 60.0, 100.0, 1.0),
        assessed(AssessmentType::Final, 90.0, 100.0, 1.0),
    ];
    approx(calculate_subject_score(&weighted).ok_or("missing")?, 77.0);

    let mut unweighted = subject_input(sid);
    unweighted.type_weights.clear();
    unweighted.assessments = vec![
        assessed(AssessmentType::Daily, 80.0, 100.0, 1.0),
        assessed(AssessmentType::Midterm, 60.0, 100.0, 1.0),
        assessed(AssessmentType::Final, 70.0, 100.0, 1.0),
    ];
    approx(calculate_subject_score(&unweighted).ok_or("missing")?, 70.0);

    let daily_id = Uuid::new_v4();
    let final_id = Uuid::new_v4();
    let mut missing = subject_input(sid);
    missing.type_weights =
        HashMap::from([(AssessmentType::Daily, 60.0), (AssessmentType::Final, 40.0)]);
    missing.assessed_items = vec![
        AssessedItem {
            id: daily_id,
            name: "UH 1".to_owned(),
            assessment_type: AssessmentType::Daily,
            max_score: 100.0,
        },
        AssessedItem {
            id: final_id,
            name: "SAS".to_owned(),
            assessment_type: AssessmentType::Final,
            max_score: 100.0,
        },
    ];
    missing.assessments = vec![ScoredAssessment {
        item_id: daily_id,
        ..assessed(AssessmentType::Daily, 80.0, 100.0, 1.0)
    }];
    let parts = rdm_parts(&missing);
    assert_eq!(parts.sumatif, Some(80));
    assert_eq!(parts.sas, Some(0));
    assert_eq!(parts.missing_item_ids, vec![final_id]);
    approx(calculate_subject_score(&missing).ok_or("missing")?, 48.0);

    let mut manual = weighted;
    manual.manual_score = Some(92.5);
    approx(calculate_subject_score(&manual).ok_or("missing")?, 93.0);
    Ok(())
}

#[test]
fn grading_rdm_rounding_and_item_values() {
    assert_eq!(round_half_up(89.5), 90);
    assert_eq!(round_half_up(76.25), 76);
    assert_eq!(round_half_up(82.499_999_9), 83);
    assert_eq!(round_half_up(82.49), 82);
    assert_eq!(to_rdm_value(17.5, 20.0), 88);
    assert_eq!(to_rdm_item_value(None, 100.0), 0);
    assert_eq!(to_rdm_item_value(Some(89.5), 100.0), 90);
}

#[test]
fn grading_rdm_sumatif_layouts_and_zero_weight_marker() {
    let zero_midterm = HashMap::from([
        (AssessmentType::Daily, 60.0),
        (AssessmentType::Midterm, 0.0),
        (AssessmentType::Final, 40.0),
    ]);
    assert!(is_type_weighted(&zero_midterm));
    let items = vec![
        (AssessmentType::Daily, 80),
        (AssessmentType::Midterm, 20),
        (AssessmentType::Final, 90),
    ];
    let plan = sumatif_plan_of(&items, |x| x.0, &zero_midterm);
    assert_eq!((plan.layout, plan.groups.len()), (SumatifLayout::Item, 1));
    assert_eq!(
        sumatif_of(&items, |x| x.0, |x| x.1, &zero_midterm),
        Some(80)
    );
    let eq_items = vec![
        (AssessmentType::Daily, 80),
        (AssessmentType::Daily, 81),
        (AssessmentType::Assignment, 90),
    ];
    let equal_w = HashMap::from([
        (AssessmentType::Daily, 30.0),
        (AssessmentType::Assignment, 30.0),
        (AssessmentType::Final, 40.0),
    ]);
    assert_eq!(
        sumatif_plan_of(&eq_items, |x| x.0, &equal_w).layout,
        SumatifLayout::Type
    );
    assert_eq!(sumatif_of(&eq_items, |x| x.0, |x| x.1, &equal_w), Some(86));
    let prop_w = HashMap::from([
        (AssessmentType::Daily, 40.0),
        (AssessmentType::Assignment, 20.0),
        (AssessmentType::Final, 40.0),
    ]);
    assert_eq!(
        sumatif_plan_of(&eq_items, |x| x.0, &prop_w).layout,
        SumatifLayout::Item
    );
    let comb = vec![
        (AssessmentType::Daily, 80),
        (AssessmentType::Assignment, 95),
    ];
    assert_eq!(
        sumatif_plan_of(&comb, |x| x.0, &prop_w).layout,
        SumatifLayout::Combined
    );
    assert_eq!(sumatif_of(&comb, |x| x.0, |x| x.1, &prop_w), Some(85));
}

#[test]
fn grading_rdm_final_weights_and_class_averages() {
    assert_eq!(
        final_weights_of(&HashMap::from([
            (AssessmentType::Daily, 20.0),
            (AssessmentType::Assignment, 20.0),
            (AssessmentType::Midterm, 20.0),
            (AssessmentType::Final, 40.0),
        ])),
        FinalWeights {
            sumatif: 60.0,
            sas: 40.0,
        }
    );
    assert_eq!(
        final_weights_of(&HashMap::new()),
        FinalWeights {
            sumatif: 1.0,
            sas: 1.0,
        }
    );

    let (mtk, ipa, uf) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    assert_eq!(
        class_averages(&[
            vec![(mtk, 88.0), (ipa, 88.0), (uf, 84.0)],
            vec![(mtk, 88.0), (ipa, 88.0)],
            vec![],
        ]),
        vec![Some(86.67), Some(58.67), None]
    );
}

#[test]
fn unsent_scores_detects_weight_changes_and_matches_canonical_snapshots() {
    let ta = sample_assignment(Uuid::new_v4(), Uuid::new_v4());
    let enr = Uuid::new_v4();
    let live = vec![sample_score_row(enr, ta, Some(80.0), false)];
    let listed = HashSet::from([enr]);
    assert!(has_unsent_scores(&live, None, &listed));
    let matching_sub = ScoreSubmissionRecord {
        id: Uuid::new_v4(),
        teaching_assignment_id: live[0].assessment_item.teaching_assignment.id,
        submitted_by_id: None,
        submitted_at: Timestamp::now(),
        weights: live[0]
            .assessment_item
            .teaching_assignment
            .assessment_weights
            .clone(),
        rows: to_submitted_rows(&live),
    };
    assert!(!has_unsent_scores(&live, Some(&matching_sub), &listed));
    let mut zero_weight_sub = matching_sub;
    zero_weight_sub.weights.push(SubmissionWeight {
        assessment_type: AssessmentType::Midterm,
        weight: 0.0,
    });
    assert!(has_unsent_scores(&live, Some(&zero_weight_sub), &listed));
}

#[test]
fn grading_competency_average_and_competition_rank() -> TestResult {
    let mut first = subject_input(Uuid::new_v4());
    first.assessments = vec![
        ScoredAssessment {
            material: Some("Aljabar".to_owned()),
            ..assessed(AssessmentType::Daily, 90.0, 100.0, 1.0)
        },
        ScoredAssessment {
            material: Some("Geometri".to_owned()),
            ..assessed(AssessmentType::Midterm, 60.0, 100.0, 1.0)
        },
        ScoredAssessment {
            material: Some("   ".to_owned()),
            ..assessed(AssessmentType::Final, 80.0, 100.0, 1.0)
        },
    ];
    let mut second = subject_input(Uuid::new_v4());
    second.assessments = vec![ScoredAssessment {
        material: Some("Statistika".to_owned()),
        ..assessed(AssessmentType::Daily, 74.999, 100.0, 1.0)
    }];
    let rows = calculate_subject_grades(&[first, second, subject_input(Uuid::new_v4())]);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].no, 1);
    assert_eq!(
        rows[0].competency.as_deref(),
        Some("Menunjukkan penguasaan yang baik dalam Aljabar, perlu ditingkatkan dalam Geometri")
    );
    assert_eq!(rows[1].score, "75");
    assert_eq!(
        rows[1].competency.as_deref(),
        Some("Menunjukkan penguasaan yang baik dalam Statistika")
    );
    approx(calculate_total_average(&rows).ok_or("avg")?, 76.5);
    assert_eq!(calculate_total_average(&[]), None);
    assert_eq!(
        competition_rank(&[Some(90.0), Some(85.0), Some(85.0), None, Some(70.0)]),
        vec![Some(1), Some(2), Some(2), None, Some(4)]
    );
    assert_eq!(
        competition_rank(&[
            Some(95.0),
            Some(95.0),
            Some(95.0),
            Some(80.0),
            Some(80.0),
            Some(60.0),
        ]),
        vec![Some(1), Some(1), Some(1), Some(4), Some(4), Some(6)]
    );
    Ok(())
}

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

#[test]
fn group_scores_handles_manual_override_and_skips_null_scores() {
    let ta_id = Uuid::new_v4();
    let sub_id = Uuid::new_v4();
    let enr_id = Uuid::new_v4();
    let assignment = sample_assignment(ta_id, sub_id);
    let rows = vec![
        sample_score_row(enr_id, assignment.clone(), None, false),
        sample_score_row(enr_id, assignment, Some(88.0), true),
    ];
    let grouped = group_scores_by_subject(&rows, |_, _| 75);
    assert_eq!(grouped.len(), 1);
    assert_eq!(grouped[0].passing_score, 75);
    assert_eq!(grouped[0].manual_score, Some(88.0));
    assert_eq!(grouped[0].assessments, Vec::new());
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
    let nilai = entry_summary(arrange_nilai_subjects(vec![
        sub("Nahwu"),
        sub("  Fiqih "),
        sub("Matematika"),
        sub("Tahfidz"),
    ]));
    assert_eq!(
        nilai[0],
        (
            1,
            Some("Pendidikan Agama Islam".to_owned()),
            Some("a".to_owned()),
            "  Fiqih ".to_owned()
        )
    );
    assert_eq!(nilai[1], (2, None, None, "Matematika".to_owned()));
    assert_eq!(
        nilai[2],
        (
            3,
            Some("Muatan Lokal".to_owned()),
            Some("a".to_owned()),
            "Tahfidz".to_owned()
        )
    );
    assert_eq!(
        nilai[3],
        (
            4,
            Some("Mapel Kepesantrenan".to_owned()),
            Some("a".to_owned()),
            "Nahwu".to_owned()
        )
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn submission_queries_gin_distinct_on_live_and_attendance_counts(pool: PgPool) -> TestResult {
    let ta1 = Uuid::new_v4();
    let ta2 = Uuid::new_v4();
    let ta3 = Uuid::new_v4();
    let enr1 = Uuid::new_v4();
    let enr2 = Uuid::new_v4();
    assert!(find_latest_submissions(&pool, &[]).await?.is_empty());

    let older_rows = json!([{
        "enrollmentId": enr1, "assessmentItemId": Uuid::new_v4(), "score": 70.0,
        "originalScore": 70.0, "adjusted": false, "note": null,
        "item": { "name": "UH 1", "type": "DAILY", "weight": 1.0, "maxScore": 100.0, "isFinalOverride": false, "material": null }
    }]);
    let newer_rows = json!([
        {
            "enrollmentId": enr1, "assessmentItemId": Uuid::new_v4(), "score": 85.0,
            "originalScore": 85.0, "adjusted": false, "note": null,
            "item": { "name": "UH 1", "type": "DAILY", "weight": 1.0, "maxScore": 100.0, "isFinalOverride": false, "material": null }
        },
        {
            "enrollmentId": enr2, "assessmentItemId": Uuid::new_v4(), "score": 90.0,
            "originalScore": 90.0, "adjusted": false, "note": null,
            "item": { "name": "ASAS", "type": "FINAL", "weight": 1.0, "maxScore": 100.0, "isFinalOverride": false, "material": null }
        }
    ]);
    let weights = json!([{ "type": "DAILY", "weight": 60.0 }, { "type": "FINAL", "weight": 40.0 }]);
    sqlx::query("INSERT INTO score_submissions (teaching_assignment_id, submitted_at, weights, rows) VALUES ($1, NOW() - INTERVAL '1 hour', $2, $3)")
        .bind(ta1).bind(&weights).bind(&older_rows).execute(&pool).await?;
    let newest_id: Uuid = sqlx::query_scalar("INSERT INTO score_submissions (teaching_assignment_id, submitted_at, weights, rows) VALUES ($1, NOW(), $2, $3) RETURNING id")
        .bind(ta1).bind(&weights).bind(&newer_rows).fetch_one(&pool).await?;
    sqlx::query("INSERT INTO score_submissions (teaching_assignment_id, submitted_at, weights, rows) VALUES ($1, NOW(), $2, $3)")
        .bind(ta2).bind(&weights).bind(json!([])).execute(&pool).await?;

    assert_eq!(
        find_assignment_ids_for_enrollment(&pool, enr1).await?,
        vec![ta1]
    );
    let latest = find_latest_submissions(&pool, &[ta1, ta2, ta3]).await?;
    assert_eq!(latest.len(), 2);
    assert_eq!(latest.get(&ta1).ok_or("ta1")?.id, newest_id);
    verify_submitted_and_live(&pool, ta1, enr1, enr2).await?;
    verify_attendance_counts(&pool, enr1).await
}

async fn mount_assignment_and_kkm_mocks(server: &MockServer, ta1: Uuid, sub_id: Uuid) {
    Mock::given(method("POST"))
        .and(path("/teaching-assignments/by-ids"))
        .and(header("x-provisioning-token", TOKEN))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{
                "id": ta1, "employeeId": Uuid::new_v4(), "classroomId": Uuid::new_v4(),
                "subjectId": sub_id, "semesterId": Uuid::new_v4(), "subjectCode": "MTK",
                "subjectName": "Matematika", "classroomCode": "7A", "classroomName": "7A",
                "classroomGradeId": Uuid::new_v4(), "classroomAcademicYearId": Uuid::new_v4(),
                "passingScore": null, "employeeUserId": null
            }]
        })))
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path("/curriculum-subjects/passing-scores"))
        .respond_with(move |req: &wiremock::Request| {
            let body: Value = serde_json::from_slice(&req.body).unwrap_or(Value::Null);
            let q = &body["queries"][0];
            ResponseTemplate::new(200).set_body_json(json!({
                "data": [{
                    "gradeId": q["gradeId"],
                    "academicYearId": q["academicYearId"],
                    "subjectId": q["subjectId"],
                    "passingScore": 78
                }]
            }))
        })
        .mount(server)
        .await;
}

async fn verify_submitted_and_live(pool: &PgPool, ta1: Uuid, enr1: Uuid, enr2: Uuid) -> TestResult {
    let server = MockServer::start().await;
    mount_assignment_and_kkm_mocks(&server, ta1, Uuid::new_v4()).await;
    let acad = HttpAcademicLookup::new(make_client(Duration::from_secs(3))?, server.uri());
    verify_submitted_path(pool, &acad, enr1).await?;
    verify_live_path(pool, &acad, ta1, enr1, enr2).await
}

async fn verify_submitted_path(pool: &PgPool, acad: &HttpAcademicLookup, enr1: Uuid) -> TestResult {
    let submitted = find_submitted_scores_for_report_card(pool, acad, enr1).await?;
    assert_eq!(submitted.len(), 1);
    assert_eq!(submitted[0].score, Some(85.0));
    let ta_ref = &submitted[0].assessment_item.teaching_assignment;
    let assessed_types: Vec<AssessmentType> = ta_ref
        .assessed_items
        .iter()
        .map(|item| item.assessment_type)
        .collect();
    assert_eq!(
        assessed_types,
        vec![AssessmentType::Daily, AssessmentType::Final]
    );
    assert_eq!(to_submitted_rows(&submitted).len(), 1);
    let kkm_map = resolve_passing_scores_for_rows(acad, &submitted).await?;
    assert_eq!(kkm_map.values().copied().collect::<Vec<_>>(), vec![78]);
    Ok(())
}

async fn verify_live_path(
    pool: &PgPool,
    acad: &HttpAcademicLookup,
    ta1: Uuid,
    enr1: Uuid,
    enr2: Uuid,
) -> TestResult {
    sqlx::query("INSERT INTO assessment_weights (teaching_assignment_id, type, weight) VALUES ($1, 'DAILY', 60), ($1, 'FINAL', 40)")
        .bind(ta1).execute(pool).await?;
    let live_uh: Uuid = sqlx::query_scalar("INSERT INTO assessment_items (teaching_assignment_id, name, type) VALUES ($1, 'UH Live', 'DAILY') RETURNING id")
        .bind(ta1).fetch_one(pool).await?;
    let live_sas: Uuid = sqlx::query_scalar("INSERT INTO assessment_items (teaching_assignment_id, name, type) VALUES ($1, 'SAS Live', 'FINAL') RETURNING id")
        .bind(ta1).fetch_one(pool).await?;
    sqlx::query("INSERT INTO student_scores (enrollment_id, assessment_item_id, score, adjusted_score) VALUES ($1, $2, 65.0, 78.0), ($3, $4, 88.0, NULL)")
        .bind(enr1).bind(live_uh).bind(enr2).bind(live_sas).execute(pool).await?;
    let live = find_live_scores_for_report_card(pool, acad, enr1).await?;
    assert_eq!(live.len(), 1);
    assert_eq!(live[0].score, Some(78.0));
    assert!(live[0].adjusted);
    let live_types: Vec<AssessmentType> = live[0]
        .assessment_item
        .teaching_assignment
        .assessed_items
        .iter()
        .map(|item| item.assessment_type)
        .collect();
    assert_eq!(
        live_types,
        vec![AssessmentType::Final, AssessmentType::Daily]
    );
    Ok(())
}

async fn verify_attendance_counts(pool: &PgPool, enr1: Uuid) -> TestResult {
    sqlx::query("INSERT INTO attendances (enrollment_id, date, status, deleted_at) VALUES ($1, '2026-10-01', 'SICK', NULL), ($1, '2026-10-02', 'EXCUSED', NULL), ($1, '2026-10-03', 'ABSENT', NULL), ($1, '2026-10-04', 'PRESENT', NULL), ($1, '2026-10-05', 'SICK', NOW())")
        .bind(enr1).execute(pool).await?;
    assert_eq!(
        get_attendance_status_counts(pool, enr1).await?,
        AttendanceStatusCounts {
            sick: 1,
            excused: 1,
            absent: 1
        }
    );
    Ok(())
}

fn make_submitted_row(
    enrollment_id: Uuid,
    item_type: AssessmentType,
    name: &str,
    score: f64,
) -> SubmittedScoreRow {
    SubmittedScoreRow {
        enrollment_id,
        assessment_item_id: Uuid::new_v4(),
        score: Some(score),
        original_score: Some(score),
        adjusted: false,
        note: None,
        item: SubmittedItemSnapshot {
            name: name.to_owned(),
            assessment_type: item_type,
            weight: 1.0,
            max_score: 100.0,
            is_final_override: false,
            material: None,
        },
    }
}

#[test]
fn submission_rows_round_trip_and_exam_helpers() {
    let ta_id = Uuid::new_v4();
    let enr1 = Uuid::new_v4();
    let sub_rec = ScoreSubmissionRecord {
        id: Uuid::new_v4(),
        teaching_assignment_id: ta_id,
        submitted_by_id: None,
        submitted_at: Timestamp::now(),
        weights: vec![SubmissionWeight {
            assessment_type: AssessmentType::Daily,
            weight: 100.0,
        }],
        rows: vec![
            make_submitted_row(enr1, AssessmentType::Daily, "UH 1", 80.0),
            make_submitted_row(Uuid::new_v4(), AssessmentType::Final, "SAS", 90.0),
        ],
    };
    let detail = TeachingAssignmentDetail {
        id: ta_id,
        employee_id: Uuid::new_v4(),
        classroom_id: Uuid::new_v4(),
        subject_id: Uuid::new_v4(),
        semester_id: Uuid::new_v4(),
        subject_code: Some("MTK".to_owned()),
        subject_name: "Matematika".to_owned(),
        classroom_code: "7A".to_owned(),
        classroom_name: None,
        classroom_grade_id: Uuid::new_v4(),
        classroom_academic_year_id: Uuid::new_v4(),
        passing_score: Some(75),
        employee_user_id: None,
    };
    let rows = to_report_card_rows(&sub_rec, enr1, &detail);
    assert_eq!(rows.len(), 1);
    let row_types: Vec<AssessmentType> = rows[0]
        .assessment_item
        .teaching_assignment
        .assessed_items
        .iter()
        .map(|item| item.assessment_type)
        .collect();
    assert_eq!(
        row_types,
        vec![AssessmentType::Daily, AssessmentType::Final]
    );
}

#[test]
fn exam_helpers_normalize_names_and_types() {
    assert_eq!(
        rapor_item_name_of(None, "ASAS Fikih (Susulan)"),
        "ASAS Fikih"
    );
    assert_eq!(rapor_item_name_of(Some("ASAS"), "Fikih (Susulan)"), "ASAS");
    assert_eq!(rapor_item_type_of(Some("MIDTERM")), AssessmentType::Midterm);
    assert_eq!(rapor_item_type_of(Some("DAILY")), AssessmentType::Final);
    assert_eq!(rapor_item_type_of(None), AssessmentType::Final);
}

fn exam_candidate(
    id: Uuid,
    name: &str,
    is_final_override: bool,
    exam_event_id: Option<Uuid>,
) -> ExamItemCandidate {
    ExamItemCandidate {
        id,
        name: name.to_owned(),
        assessment_type: AssessmentType::Final,
        is_final_override,
        exam_event_id,
    }
}

#[test]
fn find_exam_item_prefers_event_id_ignores_override_and_blocks_foreign_event() {
    let (ev1, ev2) = (Uuid::new_v4(), Uuid::new_v4());
    let (linked_id, unlinked_id, foreign_id) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    let items = vec![
        exam_candidate(Uuid::new_v4(), "ASAS Baru", true, Some(ev1)),
        exam_candidate(linked_id, "Renamed Item", false, Some(ev1)),
        exam_candidate(unlinked_id, "  ASAS Lama ", false, None),
        exam_candidate(foreign_id, "ASAS Foreign", false, Some(ev2)),
    ];
    let renamed = ExamPeriod {
        event_id: Some(ev1),
        event_name: Some("ASAS Baru".to_owned()),
        exam_title: "ASAS".to_owned(),
        exam_type: Some("FINAL".to_owned()),
    };
    assert_eq!(
        find_exam_item(&items, &renamed).map(|i| i.id),
        Some(linked_id)
    );
    let fallback = ExamPeriod {
        event_id: None,
        event_name: Some("asas lama".to_owned()),
        exam_title: "ASAS".to_owned(),
        exam_type: Some("FINAL".to_owned()),
    };
    assert_eq!(
        find_exam_item(&items, &fallback).map(|i| i.id),
        Some(unlinked_id)
    );
    let foreign = ExamPeriod {
        event_id: Some(Uuid::new_v4()),
        event_name: Some("ASAS Foreign".to_owned()),
        exam_title: "ASAS".to_owned(),
        exam_type: Some("FINAL".to_owned()),
    };
    assert!(find_exam_item(&items, &foreign).is_none());
}

#[test]
fn rapor_item_name_trims_and_ignores_blank_event_name() {
    assert_eq!(
        rapor_item_name_of(Some(""), "ASAS Fikih (Susulan)"),
        "ASAS Fikih"
    );
    assert_eq!(
        rapor_item_name_of(Some("   "), "ASAS Fikih (Susulan)"),
        "ASAS Fikih"
    );
    assert_eq!(
        rapor_item_name_of(Some("  ASAS  "), "Fikih (Susulan)"),
        "ASAS"
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn exam_sync_creates_item_preserves_adjusted_score_and_handles_missing_ta(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let cls_id = Uuid::new_v4();
    let missing_cls = Uuid::new_v4();
    let ta_id = Uuid::new_v4();
    Mock::given(method("GET"))
        .and(path("/teaching-assignments/find"))
        .and(query_param("classroomId", cls_id.to_string()))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": { "id": ta_id } })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/teaching-assignments/find"))
        .and(query_param("classroomId", missing_cls.to_string()))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    let acad = HttpAcademicLookup::new(make_client(Duration::from_secs(3))?, server.uri());

    let input = ExamSyncInput {
        enrollment_id: Uuid::new_v4(),
        classroom_id: cls_id,
        subject_id: Uuid::new_v4(),
        semester_id: Uuid::new_v4(),
        exam_title: "ASTS Fikih (Susulan)".to_owned(),
        event_id: None,
        event_name: None,
        exam_type: Some("MIDTERM".to_owned()),
        score: 76.0,
    };
    assert!(sync_exam_score_to_assessment(&pool, &acad, &input).await?);

    let item_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM assessment_items WHERE teaching_assignment_id = $1 AND name = 'ASTS Fikih' AND type = 'MIDTERM'",
    )
    .bind(ta_id).fetch_one(&pool).await?;
    sqlx::query("UPDATE student_scores SET adjusted_score = 84.0 WHERE enrollment_id = $1 AND assessment_item_id = $2")
        .bind(input.enrollment_id).bind(item_id).execute(&pool).await?;

    let second = ExamSyncInput {
        score: 80.0,
        ..input.clone()
    };
    assert!(sync_exam_score_to_assessment(&pool, &acad, &second).await?);
    let (raw_score, adjusted_score): (Option<f64>, Option<f64>) = sqlx::query_as(
        "SELECT score, adjusted_score FROM student_scores WHERE enrollment_id = $1 AND assessment_item_id = $2",
    )
    .bind(input.enrollment_id).bind(item_id).fetch_one(&pool).await?;
    assert_eq!(raw_score, Some(80.0));
    assert_eq!(adjusted_score, Some(84.0));

    let missing_input = ExamSyncInput {
        classroom_id: missing_cls,
        ..input
    };
    assert!(!sync_exam_score_to_assessment(&pool, &acad, &missing_input).await?);
    Ok(())
}

#[tokio::test]
async fn signers_and_homeroom_helpers_resolve_and_fallback() -> TestResult {
    let server = MockServer::start().await;
    let cls_id = Uuid::new_v4();
    let sem_id = Uuid::new_v4();
    let principal_uid = Uuid::new_v4();
    let wali_uid = Uuid::new_v4();
    mount_signer_mocks(&server, cls_id, sem_id, principal_uid, wali_uid).await;

    let client = make_client(Duration::from_secs(3))?;
    let acad = HttpAcademicLookup::new(client.clone(), server.uri());
    let prof = HttpProfileLookup::new(client.clone(), server.uri(), Duration::ZERO);
    let hr = HttpHrLookup::new(client, server.uri());
    verify_signers_cases(&acad, &prof, &hr, cls_id, sem_id).await?;
    verify_homeroom_and_header(&acad, sem_id).await
}

async fn verify_signers_cases(
    acad: &HttpAcademicLookup,
    prof: &HttpProfileLookup,
    hr: &HttpHrLookup,
    cls_id: Uuid,
    sem_id: Uuid,
) -> TestResult {
    let blank = SignerDto {
        name: None,
        number_label: "NUPTK".to_owned(),
        number: None,
    };
    let no_role = resolve_signers(acad, prof, hr, None, Some(cls_id), Some(sem_id)).await;
    assert_eq!(no_role.principal, blank);
    assert_eq!(no_role.homeroom.number_label, "NUPTK");
    assert_eq!(no_role.homeroom.number.as_deref(), Some("7788"));
    let with_role = resolve_signers(
        acad,
        prof,
        hr,
        Some("HEAD_ROLE"),
        Some(cls_id),
        Some(sem_id),
    )
    .await;
    assert_eq!(with_role.principal.name.as_deref(), Some("Kepala Madrasah"));
    assert_eq!(with_role.principal.number_label, "NIP");
    assert_eq!(with_role.principal.number.as_deref(), Some("197001"));

    let err_server = MockServer::start().await;
    let err_client = make_client(Duration::from_secs(3))?;
    let err_signers = resolve_signers(
        &HttpAcademicLookup::new(err_client.clone(), err_server.uri()),
        &HttpProfileLookup::new(err_client.clone(), err_server.uri(), Duration::ZERO),
        &HttpHrLookup::new(err_client, err_server.uri()),
        Some("HEAD_ROLE"),
        Some(cls_id),
        Some(sem_id),
    )
    .await;
    assert_eq!(
        err_signers,
        SignersDto {
            principal: blank.clone(),
            homeroom: blank
        }
    );
    Ok(())
}

async fn verify_homeroom_and_header(acad: &HttpAcademicLookup, sem_id: Uuid) -> TestResult {
    let sem = resolve_homeroom_semester(acad, None).await?;
    assert_eq!(sem.id, sem_id);
    assert!(sem.is_even);
    let missing = resolve_homeroom_semester(acad, Some(Uuid::new_v4())).await;
    assert!(missing.is_err_and(|err| err.status_code() == StatusCode::NOT_FOUND));
    assert_eq!(
        resolve_default_passing_score(acad).await?,
        DEFAULT_PASSING_SCORE
    );
    assert_eq!(
        resolve_print_school_header(acad).await?,
        PrintSchoolHeader {
            name: Some("MTs Persis 241".to_owned()),
            address_lines: vec!["Jl. Satu".to_owned(), "Garut".to_owned()],
        }
    );
    Ok(())
}

async fn mount_signer_mocks(
    server: &MockServer,
    cls_id: Uuid,
    sem_id: Uuid,
    principal_uid: Uuid,
    wali_uid: Uuid,
) {
    mount_signer_profile_mocks(server, cls_id, principal_uid, wali_uid).await;
    Mock::given(method("GET")).and(path("/semesters/active"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "id": sem_id, "academicYearId": Uuid::new_v4(), "typeName": "Genap", "academicYearName": "2026/2027" }
        })))
        .mount(server).await;
    Mock::given(method("GET"))
        .and(path_regex_missing_semester())
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(server)
        .await;
    Mock::given(method("GET")).and(path("/academic-settings/summary"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "defaultPassingScore": null, "weeklyHolidays": [5], "schoolName": "MTs Persis 241", "schoolAddress": "  Jl. Satu  \r\n\n Garut " }
        })))
        .mount(server).await;
}

async fn mount_signer_profile_mocks(
    server: &MockServer,
    cls_id: Uuid,
    principal_uid: Uuid,
    wali_uid: Uuid,
) {
    Mock::given(method("GET"))
        .and(path("/profiles/by-role/HEAD_ROLE"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [principal_uid] })))
        .mount(server)
        .await;
    Mock::given(method("GET")).and(path(format!("/classrooms/{cls_id}/context")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "classroom": {}, "supervisor": { "employeeId": Uuid::new_v4(), "employee": { "userId": wali_uid } } }
        })))
        .mount(server).await;
    Mock::given(method("POST"))
        .and(path("/profiles/batch"))
        .respond_with(move |req: &wiremock::Request| {
            let body: Value = serde_json::from_slice(&req.body).unwrap_or(Value::Null);
            let uid = body["userIds"][0].as_str().unwrap_or("");
            let name = if uid == principal_uid.to_string() {
                "Kepala Madrasah"
            } else {
                "Ustadz Wali"
            };
            ResponseTemplate::new(200).set_body_json(json!({ "data": [{
                "userId": uid, "identifier": "id", "isActive": true, "name": name,
                "gender": "MALE", "nik": "1", "birthPlace": "Garut", "birthDate": "1980-01-01"
            }]}))
        })
        .mount(server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/employees/by-user/{principal_uid}/numbers")))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({ "data": { "nip": "197001", "nuptk": "99" } })),
        )
        .mount(server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/employees/by-user/{wali_uid}/numbers")))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({ "data": { "nip": null, "nuptk": "7788" } })),
        )
        .mount(server)
        .await;
}

fn path_regex_missing_semester() -> wiremock::matchers::PathRegexMatcher {
    wiremock::matchers::path_regex(r"^/semesters/[0-9a-f-]+/summary$")
}

#[sqlx::test(migrations = "./migrations")]
async fn find_latest_submissions_rehydrates_renamed_and_soft_deleted_item_names(
    pool: PgPool,
) -> TestResult {
    let ta_id = Uuid::new_v4();
    let enr_id = Uuid::new_v4();
    let item_active: Uuid = sqlx::query_scalar(
        "INSERT INTO assessment_items (teaching_assignment_id, name, type) \
         VALUES ($1, 'UH Lama', 'DAILY') RETURNING id",
    )
    .bind(ta_id)
    .fetch_one(&pool)
    .await?;
    let item_deleted: Uuid = sqlx::query_scalar(
        "INSERT INTO assessment_items (teaching_assignment_id, name, type) \
         VALUES ($1, 'Tugas Lama', 'ASSIGNMENT') RETURNING id",
    )
    .bind(ta_id)
    .fetch_one(&pool)
    .await?;
    let rows = json!([
        {
            "enrollmentId": enr_id, "assessmentItemId": item_active, "score": 80.0,
            "originalScore": 80.0, "adjusted": false, "note": null,
            "item": { "name": "UH Lama", "type": "DAILY", "weight": 1.0, "maxScore": 100.0, "isFinalOverride": false, "material": null }
        },
        {
            "enrollmentId": enr_id, "assessmentItemId": item_deleted, "score": 90.0,
            "originalScore": 90.0, "adjusted": false, "note": null,
            "item": { "name": "Tugas Lama", "type": "ASSIGNMENT", "weight": 1.0, "maxScore": 100.0, "isFinalOverride": false, "material": null }
        }
    ]);
    sqlx::query(
        "INSERT INTO score_submissions (teaching_assignment_id, weights, rows) VALUES ($1, $2, $3)",
    )
    .bind(ta_id)
    .bind(json!([]))
    .bind(&rows)
    .execute(&pool)
    .await?;

    sqlx::query("UPDATE assessment_items SET name = 'UH Baru' WHERE id = $1")
        .bind(item_active)
        .execute(&pool)
        .await?;
    sqlx::query(
        "UPDATE assessment_items SET name = 'Tugas Baru', deleted_at = NOW() WHERE id = $1",
    )
    .bind(item_deleted)
    .execute(&pool)
    .await?;

    let latest = find_latest_submissions(&pool, &[ta_id]).await?;
    let sub = latest.get(&ta_id).ok_or("missing submission")?;
    assert_eq!(sub.rows[0].item.name, "UH Baru");
    assert_eq!(sub.rows[1].item.name, "Tugas Baru");
    Ok(())
}
