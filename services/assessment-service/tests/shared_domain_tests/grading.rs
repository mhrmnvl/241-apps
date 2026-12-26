use std::collections::{HashMap, HashSet};

use crate::common::TestResult;
use crate::helpers::{approx, assessed, sample_assignment, sample_score_row, subject_input};
use assessment_service::shared::grading::{
    AssessedItem, FinalWeights, ScoredAssessment, SubmissionWeight, SummativeLayout,
    calculate_subject_grades, calculate_subject_score, calculate_total_average, class_averages,
    competition_rank, final_weights_of, group_scores_by_subject, is_type_weighted, predicate_for,
    rdm_parts, round_half_up, summative_of, summative_plan_of, to_rdm_item_value, to_rdm_value,
};
use assessment_service::shared::submission_rows::{ScoreSubmissionRecord, to_submitted_rows};
use assessment_service::shared::types::{AssessmentType, PredicateLetter};
use assessment_service::shared::unsent_scores::has_unsent_scores;
use jiff::Timestamp;
use uuid::Uuid;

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
        assessed(AssessmentType::Final, 60.0, 100.0, 1.0),
    ];
    approx(calculate_subject_score(&unweighted).ok_or("missing")?, 72.0);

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
    assert_eq!(parts.summative, Some(80));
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
fn grading_rdm_summative_layouts_and_zero_weight_marker() {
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
    let plan = summative_plan_of(&items, |x| x.0, &zero_midterm);
    assert_eq!((plan.layout, plan.groups.len()), (SummativeLayout::Item, 1));
    assert_eq!(
        summative_of(&items, |x| x.0, |x| x.1, &zero_midterm),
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
        summative_plan_of(&eq_items, |x| x.0, &equal_w).layout,
        SummativeLayout::Type
    );
    assert_eq!(
        summative_of(&eq_items, |x| x.0, |x| x.1, &equal_w),
        Some(86)
    );
}

#[test]
fn grading_rdm_unequal_type_weights_combine_single_items() {
    let eq_items = vec![
        (AssessmentType::Daily, 80),
        (AssessmentType::Daily, 81),
        (AssessmentType::Assignment, 90),
    ];
    let prop_w = HashMap::from([
        (AssessmentType::Daily, 40.0),
        (AssessmentType::Assignment, 20.0),
        (AssessmentType::Final, 40.0),
    ]);
    assert_eq!(
        summative_plan_of(&eq_items, |x| x.0, &prop_w).layout,
        SummativeLayout::Item
    );
    let comb = vec![
        (AssessmentType::Daily, 80),
        (AssessmentType::Assignment, 95),
    ];
    assert_eq!(
        summative_plan_of(&comb, |x| x.0, &prop_w).layout,
        SummativeLayout::Combined
    );
    assert_eq!(summative_of(&comb, |x| x.0, |x| x.1, &prop_w), Some(85));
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
            summative: 60.0,
            sas: 40.0,
        }
    );
    assert_eq!(
        final_weights_of(&HashMap::new()),
        FinalWeights {
            summative: 60.0,
            sas: 40.0,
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
