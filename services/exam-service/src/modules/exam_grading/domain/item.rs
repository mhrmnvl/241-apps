use std::collections::HashMap;

use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::modules::exam_sessions::{ExamAnswerRecord, ExamSession};
use crate::modules::questions::{
    AnswerPayload, ChoiceKey, ItemResolution, PaperSource, QuestionContent, QuestionType,
};

use super::{GradingSessionDetail, GradingSessionSummary};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GradingChoice {
    pub key: String,
    pub html: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GradingItem {
    pub question_id: Uuid,
    pub number: usize,
    pub question_type: QuestionType,
    pub manual: bool,
    pub body_html: String,
    pub points: f64,
    pub guide_html: Option<String>,
    pub accepted_answers: Option<Vec<String>>,
    pub choices: Option<Vec<GradingChoice>>,
    pub correct_keys: Option<Vec<String>>,
    pub correct_value: Option<bool>,
    pub answer: Option<AnswerPayload>,
    pub score: Option<f64>,
    pub note: Option<String>,
    pub graded_at: Option<DateTime<Utc>>,
    pub needs_grading: bool,
}

pub const fn is_manual_question(q_type: QuestionType) -> bool {
    matches!(q_type, QuestionType::ShortAnswer | QuestionType::Essay)
}

pub fn is_blank_answer(answer: Option<&ExamAnswerRecord>) -> bool {
    match answer.map(|a| &a.answer) {
        None => true,
        Some(AnswerPayload::Text { text }) => text.trim().is_empty(),
        Some(AnswerPayload::Keys { keys }) => keys.is_empty(),
        Some(AnswerPayload::Key { .. } | AnswerPayload::Value { .. }) => false,
    }
}

pub fn by_position(sources: &[PaperSource]) -> Vec<PaperSource> {
    let mut sorted = sources.to_vec();
    sorted.sort_by_key(|src| src.position.unwrap_or(0));
    sorted
}

fn effective_content(source: &PaperSource) -> &QuestionContent {
    if source.resolution == ItemResolution::KeyOverride {
        source.override_content.as_ref().unwrap_or(&source.content)
    } else {
        &source.content
    }
}

const fn choice_key_str(key: ChoiceKey) -> &'static str {
    match key {
        ChoiceKey::A => "A",
        ChoiceKey::B => "B",
        ChoiceKey::C => "C",
        ChoiceKey::D => "D",
        ChoiceKey::E => "E",
    }
}

fn extract_choices(content: &QuestionContent) -> Option<Vec<GradingChoice>> {
    let raw = match content {
        QuestionContent::MultipleChoice(mc) => &mc.choices,
        QuestionContent::MultipleResponse(mr) => &mr.choices,
        _ => return None,
    };
    Some(
        raw.iter()
            .map(|c| GradingChoice {
                key: choice_key_str(c.key).to_owned(),
                html: c.html.clone(),
            })
            .collect(),
    )
}

fn extract_correct_keys(q_type: QuestionType, content: &QuestionContent) -> Option<Vec<String>> {
    match (q_type, content) {
        (QuestionType::MultipleChoice, QuestionContent::MultipleChoice(mc)) => {
            Some(vec![choice_key_str(mc.answer.key).to_owned()])
        }
        (QuestionType::MultipleResponse, QuestionContent::MultipleResponse(mr)) => Some(
            mr.answer
                .keys
                .iter()
                .map(|k| choice_key_str(*k).to_owned())
                .collect(),
        ),
        _ => None,
    }
}

pub fn to_grading_item(
    source: &PaperSource,
    number: usize,
    answer: Option<&ExamAnswerRecord>,
) -> GradingItem {
    let manual = is_manual_question(source.question_type);
    let content = effective_content(source);
    let guide_html = match (source.question_type, content) {
        (QuestionType::Essay, QuestionContent::Essay(es)) => es.guide_html.clone(),
        _ => None,
    };
    let accepted_answers = match (source.question_type, content) {
        (QuestionType::ShortAnswer, QuestionContent::ShortAnswer(sa)) => {
            Some(sa.answer.accepted.clone())
        }
        _ => None,
    };
    let correct_value = match (source.question_type, content) {
        (QuestionType::TrueFalse, QuestionContent::TrueFalse(tf)) => Some(tf.answer.value),
        _ => None,
    };
    let score = if source.resolution == ItemResolution::BonusAll {
        Some(source.points)
    } else if manual {
        answer.and_then(|a| a.score)
    } else {
        Some(answer.and_then(|a| a.score).unwrap_or(0.0))
    };
    let needs_grading =
        manual && !is_blank_answer(answer) && answer.is_some_and(|a| a.score.is_none());

    GradingItem {
        question_id: source.question_id,
        number,
        question_type: source.question_type,
        manual,
        body_html: source.body_html.clone(),
        points: source.points,
        guide_html,
        accepted_answers,
        choices: extract_choices(content),
        correct_keys: extract_correct_keys(source.question_type, content),
        correct_value,
        answer: answer.map(|a| a.answer.clone()),
        score,
        note: answer.and_then(|a| a.grade_note.clone()),
        graded_at: answer.and_then(|a| a.graded_at),
        needs_grading,
    }
}

pub fn to_grading_session_detail(
    session: &ExamSession,
    sources: &[PaperSource],
    answers: &[ExamAnswerRecord],
    student_name: Option<String>,
    student_nis: Option<String>,
    participant_number: Option<String>,
) -> GradingSessionDetail {
    let answer_of: HashMap<Uuid, &ExamAnswerRecord> =
        answers.iter().map(|row| (row.question_id, row)).collect();
    let items = by_position(sources)
        .iter()
        .enumerate()
        .map(|(idx, src)| to_grading_item(src, idx + 1, answer_of.get(&src.question_id).copied()))
        .collect();
    GradingSessionDetail {
        session: GradingSessionSummary {
            session_id: session.id,
            schedule_id: session.schedule_id,
            student_id: session.student_id,
            student_name,
            student_nis,
            participant_number,
            status: session.status,
            raw_score: session.raw_score,
            max_score: session.max_score,
        },
        items,
    }
}
