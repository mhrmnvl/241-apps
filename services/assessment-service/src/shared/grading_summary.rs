use std::collections::HashSet;

use uuid::Uuid;

use super::grading::{SubjectGradeInput, calculate_subject_score, predicate_for, round2};
use crate::shared::types::{AssessmentType, PredicateLetter};

const MAX_COMPETENCY_ITEMS: usize = 3;

#[derive(Debug, Clone, PartialEq)]
pub struct SubjectGradeRow {
    pub no: usize,
    pub subject_id: Uuid,
    pub code: String,
    pub name: String,
    pub score: String,
    pub score_value: f64,
    pub passing_score: i32,
    pub predicate: PredicateLetter,
    pub description: String,
    pub is_complete: bool,
    pub competency: Option<String>,
}

fn mastery_label(score: f64) -> &'static str {
    if score >= 80.0 {
        "sangat baik"
    } else if score >= 70.0 {
        "baik"
    } else if score >= 60.0 {
        "cukup"
    } else {
        "perlu bimbingan"
    }
}

const fn is_exam_assessment(assessment_type: AssessmentType) -> bool {
    matches!(
        assessment_type,
        AssessmentType::Midterm | AssessmentType::Final
    )
}

fn join_competency_list(items: &[&str]) -> String {
    match items {
        [] => String::new(),
        [only] => (*only).to_owned(),
        [first, second] => format!("{first} dan {second}"),
        [head @ .., last] => format!("{}, dan {last}", head.join(", ")),
    }
}

fn rated_competencies(subject: &SubjectGradeInput) -> Vec<(&str, f64)> {
    let from_material: Vec<(&str, f64)> = subject
        .assessments
        .iter()
        .filter(|item| item.max_score > 0.0)
        .filter_map(|item| {
            let text = item.material.as_deref()?.trim();
            (!text.is_empty()).then_some((text, (item.score / item.max_score) * 100.0))
        })
        .collect();
    let mut rated = if from_material.is_empty() {
        subject
            .assessments
            .iter()
            .filter(|item| !is_exam_assessment(item.assessment_type) && item.max_score > 0.0)
            .filter_map(|item| {
                let text = item.name.trim();
                (!text.is_empty()).then_some((text, (item.score / item.max_score) * 100.0))
            })
            .collect()
    } else {
        from_material
    };
    rated.sort_by(|a, b| b.1.total_cmp(&a.1));
    let mut seen = HashSet::new();
    rated
        .into_iter()
        .filter(|(text, _)| seen.insert(text.to_lowercase()))
        .collect()
}

pub fn competency_text(subject: &SubjectGradeInput, score_value: f64) -> Option<String> {
    let unique = rated_competencies(subject);
    let &(lead_text, _) = unique.first()?;
    let passing = f64::from(subject.passing_score);
    let passed: Vec<&str> = unique
        .iter()
        .filter(|(_, pct)| *pct >= passing)
        .map(|(text, _)| *text)
        .collect();
    let strong: Vec<&str> = if passed.is_empty() {
        vec![lead_text]
    } else {
        passed.iter().copied().take(MAX_COMPETENCY_ITEMS).collect()
    };
    let weak_pool: Vec<&str> = if passed.is_empty() {
        unique.iter().skip(1).map(|(text, _)| *text).collect()
    } else {
        unique
            .iter()
            .filter(|(_, pct)| *pct < passing)
            .map(|(text, _)| *text)
            .collect()
    };
    let weak: Vec<&str> = weak_pool
        .into_iter()
        .rev()
        .take(MAX_COMPETENCY_ITEMS)
        .collect();
    let head = format!(
        "Menunjukkan penguasaan yang {} dalam {}",
        mastery_label(score_value),
        join_competency_list(&strong)
    );
    if weak.is_empty() {
        Some(head)
    } else {
        Some(format!(
            "{head}, perlu ditingkatkan dalam {}",
            join_competency_list(&weak)
        ))
    }
}

pub fn calculate_subject_grades(subjects: &[SubjectGradeInput]) -> Vec<SubjectGradeRow> {
    let mut rows = Vec::new();
    for subject in subjects {
        let Some(score_value) = calculate_subject_score(subject) else {
            continue;
        };
        let outcome = predicate_for(score_value, subject.passing_score);
        rows.push(SubjectGradeRow {
            no: rows.len() + 1,
            subject_id: subject.subject_id,
            code: subject.subject_code.clone().unwrap_or_default(),
            name: subject.subject_name.clone(),
            score: format!("{score_value:.0}"),
            score_value,
            passing_score: subject.passing_score,
            predicate: outcome.predicate,
            description: outcome.description.to_owned(),
            is_complete: outcome.is_complete,
            competency: competency_text(subject, score_value),
        });
    }
    rows
}

pub fn class_averages(students: &[Vec<(Uuid, f64)>]) -> Vec<Option<f64>> {
    let subjects: HashSet<Uuid> = students
        .iter()
        .flat_map(|rows| rows.iter().map(|(id, _)| *id))
        .collect();
    let subject_count = u32::try_from(subjects.len()).unwrap_or(u32::MAX);
    students
        .iter()
        .map(|rows| {
            if rows.is_empty() || subject_count == 0 {
                return None;
            }
            let total: f64 = rows.iter().map(|(_, score)| *score).sum();
            Some(round2(total / f64::from(subject_count)))
        })
        .collect()
}

pub fn calculate_total_average(rows: &[SubjectGradeRow]) -> Option<f64> {
    let count = u32::try_from(rows.len()).ok().filter(|&len| len > 0)?;
    let total: f64 = rows.iter().map(|row| row.score_value).sum();
    Some(round2(total / f64::from(count)))
}

pub fn dense_rank(values: &[Option<f64>]) -> Vec<Option<i32>> {
    let mut distinct: Vec<f64> = values
        .iter()
        .flatten()
        .copied()
        .filter(|value| value.is_finite())
        .collect();
    distinct.sort_by(|a, b| b.total_cmp(a));
    distinct.dedup_by(|a, b| (*a - *b).abs() == 0.0);
    values
        .iter()
        .map(|value| {
            let target = (*value)?;
            distinct
                .iter()
                .position(|&candidate| (candidate - target).abs() == 0.0)
                .and_then(|pos| i32::try_from(pos + 1).ok())
        })
        .collect()
}
