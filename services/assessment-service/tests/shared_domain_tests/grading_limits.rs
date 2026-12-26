use std::collections::HashMap;

use crate::common::TestResult;
use crate::helpers::{assessed, sample_assignment, sample_score_row, subject_input};
use assessment_service::shared::grading::{
    FinalWeights, competency_text, final_weights_of, group_scores_by_subject, predicate_for,
    rdm_parts, to_rdm_value,
};
use assessment_service::shared::types::{AssessmentType, PredicateLetter};
use uuid::Uuid;

#[test]
fn a_score_on_the_limit_gets_the_better_letter() {
    let expected = [
        (69.9, PredicateLetter::D),
        (70.0, PredicateLetter::C),
        (79.9, PredicateLetter::C),
        (80.0, PredicateLetter::B),
        (89.9, PredicateLetter::B),
        (90.0, PredicateLetter::A),
    ];
    for (score, letter) in expected {
        assert_eq!(predicate_for(score, 70).predicate, letter, "{score}");
    }
}

#[test]
fn a_typed_final_score_is_counted_out_of_its_maximum() {
    let mut row = sample_score_row(
        Uuid::new_v4(),
        sample_assignment(Uuid::new_v4(), Uuid::new_v4()),
        Some(44.0),
        true,
    );
    for (max_score, expected) in [(50.0, 88.0), (100.0, 44.0), (0.0, 44.0)] {
        row.assessment_item.max_score = max_score;
        let grouped = group_scores_by_subject(std::slice::from_ref(&row), |_, _| 75);
        assert_eq!(grouped[0].manual_score, Some(expected), "of {max_score}");
    }
}

#[test]
fn the_share_of_the_exam_may_be_empty_or_the_bigger_one() {
    let share = |weights: &[(AssessmentType, f64)]| {
        final_weights_of(&weights.iter().copied().collect::<HashMap<_, _>>())
    };
    assert_eq!(
        share(&[(AssessmentType::Daily, 100.0)]),
        FinalWeights {
            summative: 100.0,
            sas: 0.0
        }
    );
    assert_eq!(
        share(&[(AssessmentType::Daily, 30.0), (AssessmentType::Final, 70.0)]),
        FinalWeights {
            summative: 30.0,
            sas: 70.0
        }
    );
}

#[test]
fn a_score_that_cannot_be_divided_becomes_zero_and_its_item_is_left_out() {
    assert_eq!(to_rdm_value(10.0, 0.0), 0);
    assert_eq!(to_rdm_value(f64::INFINITY, 100.0), 0);
    assert_eq!(to_rdm_value(10.0, f64::INFINITY), 0);

    let mut subject = subject_input(Uuid::new_v4());
    subject.assessments = vec![
        assessed(AssessmentType::Daily, 80.0, 100.0, 1.0),
        assessed(AssessmentType::Daily, 10.0, 0.0, 1.0),
    ];
    assert_eq!(rdm_parts(&subject).summative, Some(80));
}

#[test]
fn the_word_for_mastery_changes_at_80_70_and_60() -> TestResult {
    let mut subject = subject_input(Uuid::new_v4());
    subject.assessments = vec![assessed(AssessmentType::Daily, 80.0, 100.0, 1.0)];
    let expected = [
        (80.0, "yang sangat baik dalam"),
        (79.0, "yang baik dalam"),
        (70.0, "yang baik dalam"),
        (69.0, "yang cukup dalam"),
        (60.0, "yang cukup dalam"),
        (59.0, "yang perlu bimbingan dalam"),
    ];
    for (score, words) in expected {
        let text = competency_text(&subject, score).ok_or("no text")?;
        assert!(text.contains(words), "{score}: {text}");
    }
    Ok(())
}

#[test]
fn a_topic_is_judged_out_of_its_own_maximum() {
    let topic = |name: &str, score: f64, max_score: f64| {
        let mut item = assessed(AssessmentType::Daily, score, max_score, 1.0);
        item.name = name.to_owned();
        item
    };
    let mut subject = subject_input(Uuid::new_v4());
    subject.assessments = vec![
        topic("Tajwid", 45.0, 50.0),
        topic("Tahfiz", 45.0, 100.0),
        topic("Kitabah", 5.0, 0.0),
        topic("Imla", 75.0, 100.0),
    ];
    assert_eq!(
        competency_text(&subject, 80.0).as_deref(),
        Some(
            "Menunjukkan penguasaan yang sangat baik dalam Tajwid dan Imla, \
             perlu ditingkatkan dalam Tahfiz"
        )
    );
    for item in &mut subject.assessments {
        item.material = Some(std::mem::take(&mut item.name));
    }
    assert_eq!(
        competency_text(&subject, 80.0).as_deref(),
        Some(
            "Menunjukkan penguasaan yang sangat baik dalam Tajwid dan Imla, \
             perlu ditingkatkan dalam Tahfiz"
        )
    );
}
