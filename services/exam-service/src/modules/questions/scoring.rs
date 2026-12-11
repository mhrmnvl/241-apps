use std::collections::{HashMap, HashSet};

use unicode_normalization::UnicodeNormalization;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::questions::content::{
    ChoiceKey, QuestionContent, QuestionType, ShortAnswerAnswer,
};
use crate::modules::questions::domain::{
    AnswerPayload, ExamAnswerForScoring, ItemResolution, PaperSource, ScoredAnswer, SessionResult,
};

pub const MIN_RECOVERY_REASON_LENGTH: usize = 5;
pub const MAX_REASON_LENGTH: usize = 300;

fn round4(value: f64) -> f64 {
    (value * 10_000.0).round() / 10_000.0
}

fn round2(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

fn is_arabic_harakat(ch: char) -> bool {
    matches!(
        ch,
        '\u{0610}'..='\u{061A}'
            | '\u{0640}'
            | '\u{064B}'..='\u{065F}'
            | '\u{0670}'
            | '\u{06D6}'..='\u{06ED}'
    )
}

fn normalize_short_text(text: &str, ignore_case: bool, ignore_harakat: bool) -> String {
    let nfc: String = text.nfc().collect();
    let collapsed = nfc.split_whitespace().collect::<Vec<_>>().join(" ");
    let stripped = if ignore_harakat {
        collapsed
            .chars()
            .filter(|&c| !is_arabic_harakat(c))
            .collect()
    } else {
        collapsed
    };
    if ignore_case {
        stripped.to_lowercase()
    } else {
        stripped
    }
}

pub fn match_short_answer(given: &str, answer: &ShortAnswerAnswer) -> bool {
    let normalized = normalize_short_text(given, answer.ignore_case, answer.ignore_harakat);
    if normalized.is_empty() {
        return false;
    }
    answer.accepted.iter().any(|item| {
        normalize_short_text(item, answer.ignore_case, answer.ignore_harakat) == normalized
    })
}

pub fn score_answer(
    q_type: QuestionType,
    content: &QuestionContent,
    answer: Option<&AnswerPayload>,
    points: f64,
) -> Option<f64> {
    match (q_type, content) {
        (QuestionType::MultipleChoice, QuestionContent::MultipleChoice(mc)) => {
            let correct =
                matches!(answer, Some(AnswerPayload::Key { key }) if *key == mc.answer.key);
            Some(if correct { points } else { 0.0 })
        }
        (QuestionType::TrueFalse, QuestionContent::TrueFalse(tf)) => {
            let correct =
                matches!(answer, Some(AnswerPayload::Value { value }) if *value == tf.answer.value);
            Some(if correct { points } else { 0.0 })
        }
        (QuestionType::MultipleResponse, QuestionContent::MultipleResponse(mr)) => {
            let Some(AnswerPayload::Keys { keys }) = answer else {
                return Some(0.0);
            };
            let correct: HashSet<ChoiceKey> = mr.answer.keys.iter().copied().collect();
            let denom = u32::try_from(correct.len()).ok().filter(|&n| n > 0)?;
            let right = keys.iter().filter(|k| correct.contains(k)).count();
            let wrong = keys.len().saturating_sub(right);
            let net = u32::try_from(right.saturating_sub(wrong)).unwrap_or(0);
            Some(round4((points * f64::from(net)) / f64::from(denom)))
        }
        (QuestionType::ShortAnswer, QuestionContent::ShortAnswer(sa)) => {
            let Some(AnswerPayload::Text { text }) = answer else {
                return None;
            };
            match_short_answer(text, &sa.answer).then_some(points)
        }
        _ => None,
    }
}

fn is_blank_answer(answer: &ExamAnswerForScoring) -> bool {
    matches!(&answer.answer, AnswerPayload::Text { text } if text.trim().is_empty())
}

fn score_source(source: &PaperSource, answer: Option<&ExamAnswerForScoring>) -> Option<f64> {
    if source.resolution == ItemResolution::BonusAll {
        return Some(source.points);
    }
    if let Some(ans) = answer
        && ans.graded_at.is_some()
        && ans.score.is_some()
    {
        return ans.score;
    }
    let effective = if source.resolution == ItemResolution::KeyOverride {
        source.override_content.as_ref().unwrap_or(&source.content)
    } else {
        &source.content
    };
    let auto = score_answer(
        source.question_type,
        effective,
        answer.map(|a| &a.answer),
        source.points,
    );
    match auto {
        Some(score) => Some(score),
        None => match answer {
            None => Some(0.0),
            Some(ans) if is_blank_answer(ans) => Some(0.0),
            Some(_) if source.question_type == QuestionType::ShortAnswer => None,
            Some(ans) => ans.score,
        },
    }
}

pub fn compute_session_result(
    sources: &[PaperSource],
    answers: &[ExamAnswerForScoring],
) -> SessionResult {
    let answer_of: HashMap<Uuid, &ExamAnswerForScoring> =
        answers.iter().map(|row| (row.question_id, row)).collect();
    let mut scores = Vec::with_capacity(answers.len());
    let mut raw_score = 0.0;
    let mut max_score = 0.0;
    let mut pending_manual = 0;

    for source in sources {
        max_score += source.points;
        let answer = answer_of.get(&source.question_id).copied();
        let score = score_source(source, answer);
        match score {
            Some(value) => raw_score += value,
            None => pending_manual += 1,
        }
        if let Some(ans) = answer {
            scores.push(ScoredAnswer {
                answer_id: ans.id,
                score,
            });
        }
    }

    SessionResult {
        scores,
        raw_score: round2(raw_score),
        max_score,
        pending_manual,
    }
}

pub fn assert_recovery_reason(reason: Option<&str>) -> Result<String, ExamError> {
    let trimmed = reason.unwrap_or("").trim();
    if trimmed.chars().count() < MIN_RECOVERY_REASON_LENGTH {
        return Err(ExamError::bad_request_code(
            "REASON_REQUIRED",
            "Alasan tindakan wajib diisi minimal 5 karakter",
        ));
    }
    Ok(trimmed.chars().take(MAX_REASON_LENGTH).collect())
}

#[cfg(test)]
mod tests {
    use chrono::{TimeZone, Utc};

    use super::*;
    use crate::modules::questions::content::{
        BooleanAnswer, Choice, EssayContent, MultiKeyAnswer, MultipleChoiceContent,
        MultipleResponseContent, ShortAnswerContent, SingleKeyAnswer, TrueFalseContent,
    };

    fn choices(keys: &[ChoiceKey]) -> Vec<Choice> {
        keys.iter()
            .map(|&key| Choice {
                key,
                html: format!("{key:?}"),
            })
            .collect()
    }

    fn mc_content(key: ChoiceKey) -> QuestionContent {
        QuestionContent::MultipleChoice(MultipleChoiceContent {
            choices: choices(&[ChoiceKey::A, ChoiceKey::B, ChoiceKey::C, ChoiceKey::D]),
            answer: SingleKeyAnswer { key },
        })
    }

    fn mr_content(keys: Vec<ChoiceKey>) -> QuestionContent {
        QuestionContent::MultipleResponse(MultipleResponseContent {
            choices: choices(&[ChoiceKey::A, ChoiceKey::B, ChoiceKey::C, ChoiceKey::D]),
            answer: MultiKeyAnswer { keys },
        })
    }

    fn tf_content(value: bool) -> QuestionContent {
        QuestionContent::TrueFalse(TrueFalseContent {
            answer: BooleanAnswer { value },
        })
    }

    fn short_content(
        accepted: Vec<&str>,
        ignore_case: bool,
        ignore_harakat: bool,
    ) -> QuestionContent {
        QuestionContent::ShortAnswer(ShortAnswerContent {
            answer: ShortAnswerAnswer {
                accepted: accepted.into_iter().map(str::to_owned).collect(),
                ignore_case,
                ignore_harakat,
            },
        })
    }

    #[test]
    fn scores_multiple_choice_and_true_false_all_or_nothing() {
        let mc = mc_content(ChoiceKey::B);
        assert_eq!(
            score_answer(
                QuestionType::MultipleChoice,
                &mc,
                Some(&AnswerPayload::Key { key: ChoiceKey::B }),
                3.0
            ),
            Some(3.0)
        );
        assert_eq!(
            score_answer(
                QuestionType::MultipleChoice,
                &mc,
                Some(&AnswerPayload::Key { key: ChoiceKey::A }),
                3.0
            ),
            Some(0.0)
        );
        assert_eq!(
            score_answer(QuestionType::MultipleChoice, &mc, None, 3.0),
            Some(0.0)
        );

        let tf = tf_content(true);
        assert_eq!(
            score_answer(
                QuestionType::TrueFalse,
                &tf,
                Some(&AnswerPayload::Value { value: true }),
                2.0
            ),
            Some(2.0)
        );
        assert_eq!(
            score_answer(
                QuestionType::TrueFalse,
                &tf,
                Some(&AnswerPayload::Value { value: false }),
                2.0
            ),
            Some(0.0)
        );
        assert_eq!(
            score_answer(QuestionType::TrueFalse, &tf, None, 2.0),
            Some(0.0)
        );
    }

    fn score_mr(mr: &QuestionContent, keys: Vec<ChoiceKey>, points: f64) -> Option<f64> {
        score_answer(
            QuestionType::MultipleResponse,
            mr,
            Some(&AnswerPayload::Keys { keys }),
            points,
        )
    }

    fn score_short(sa: &QuestionContent, text: &str, points: f64) -> Option<f64> {
        score_answer(
            QuestionType::ShortAnswer,
            sa,
            Some(&AnswerPayload::Text {
                text: text.to_owned(),
            }),
            points,
        )
    }

    #[test]
    fn scores_multiple_response_with_penalty_floor_zero_and_four_decimal_rounding() {
        let mr = mr_content(vec![ChoiceKey::A, ChoiceKey::B]);
        assert_eq!(
            score_mr(&mr, vec![ChoiceKey::A, ChoiceKey::B], 4.0),
            Some(4.0)
        );
        assert_eq!(score_mr(&mr, vec![ChoiceKey::A], 4.0), Some(2.0));
        assert_eq!(
            score_mr(&mr, vec![ChoiceKey::A, ChoiceKey::C], 4.0),
            Some(0.0)
        );
        assert_eq!(
            score_mr(&mr, vec![ChoiceKey::A, ChoiceKey::B, ChoiceKey::C], 4.0),
            Some(2.0)
        );
        assert_eq!(
            score_mr(&mr, vec![ChoiceKey::C, ChoiceKey::D], 4.0),
            Some(0.0)
        );
        assert_eq!(
            score_answer(QuestionType::MultipleResponse, &mr, None, 4.0),
            Some(0.0)
        );

        let three = mr_content(vec![ChoiceKey::A, ChoiceKey::B, ChoiceKey::C]);
        assert_eq!(score_mr(&three, vec![ChoiceKey::A], 1.0), Some(0.3333));
    }

    #[test]
    fn scores_short_answer_case_and_none_on_miss_or_essay() {
        let sa = short_content(vec!["Jakarta", "DKI Jakarta"], true, false);
        assert_eq!(score_short(&sa, "  dki   jakarta ", 3.0), Some(3.0));
        assert_eq!(score_short(&sa, "Bandung", 3.0), None);
        assert_eq!(score_short(&sa, "   ", 3.0), None);
        assert_eq!(
            score_answer(QuestionType::ShortAnswer, &sa, None, 3.0),
            None
        );

        let case_sensitive = short_content(vec!["Jakarta"], false, false);
        assert_eq!(score_short(&case_sensitive, "jakarta", 3.0), None);

        let essay = QuestionContent::Essay(EssayContent { guide_html: None });
        assert_eq!(
            score_answer(
                QuestionType::Essay,
                &essay,
                Some(&AnswerPayload::Text {
                    text: "panjang".to_owned()
                }),
                5.0
            ),
            None
        );
    }

    #[test]
    fn scores_short_answer_with_nfc_and_arabic_harakat_stripping() {
        let arabic_ignore = short_content(vec!["كَتَبَ"], true, true);
        assert_eq!(score_short(&arabic_ignore, "كتب", 2.0), Some(2.0));

        let arabic_strict = short_content(vec!["كَتَبَ"], true, false);
        assert_eq!(score_short(&arabic_strict, "كتب", 2.0), None);

        let nfc_key = short_content(vec!["\u{00E9}"], false, false);
        assert_eq!(score_short(&nfc_key, "e\u{0301}", 2.0), Some(2.0));
    }

    fn paper_source(
        question_id: Uuid,
        question_type: QuestionType,
        content: QuestionContent,
        points: f64,
        resolution: ItemResolution,
        override_content: Option<QuestionContent>,
    ) -> PaperSource {
        PaperSource {
            question_id,
            question_type,
            body_html: String::new(),
            content,
            points,
            position: None,
            resolution,
            override_content,
        }
    }

    fn make_ans(
        question_id: Uuid,
        answer: AnswerPayload,
        score: Option<f64>,
        graded_at: Option<chrono::DateTime<Utc>>,
    ) -> ExamAnswerForScoring {
        ExamAnswerForScoring {
            id: Uuid::new_v4(),
            question_id,
            answer,
            score,
            graded_at,
        }
    }

    #[test]
    fn compute_session_result_honors_bonus_all_and_key_override() {
        let (q_mc, q_ov) = (Uuid::new_v4(), Uuid::new_v4());
        let sources = vec![
            paper_source(
                q_mc,
                QuestionType::MultipleChoice,
                mc_content(ChoiceKey::B),
                2.0,
                ItemResolution::BonusAll,
                None,
            ),
            paper_source(
                q_ov,
                QuestionType::MultipleChoice,
                mc_content(ChoiceKey::B),
                2.0,
                ItemResolution::KeyOverride,
                Some(mc_content(ChoiceKey::A)),
            ),
        ];
        let answers = vec![
            make_ans(
                q_mc,
                AnswerPayload::Key { key: ChoiceKey::C },
                Some(0.0),
                None,
            ),
            make_ans(
                q_ov,
                AnswerPayload::Key { key: ChoiceKey::A },
                Some(0.0),
                None,
            ),
        ];
        let result = compute_session_result(&sources, &answers);
        assert_eq!(result.raw_score, 4.0);
        assert_eq!(result.max_score, 4.0);
        assert_eq!(result.pending_manual, 0);
        assert_eq!(
            result.scores.iter().map(|s| s.score).collect::<Vec<_>>(),
            vec![Some(2.0), Some(2.0)]
        );
    }

    #[test]
    fn compute_session_result_honors_manual_grade_and_blank_essay() {
        let (q_sa, q_es) = (Uuid::new_v4(), Uuid::new_v4());
        let sources = vec![
            paper_source(
                q_sa,
                QuestionType::ShortAnswer,
                short_content(vec!["x"], true, true),
                3.0,
                ItemResolution::Normal,
                None,
            ),
            paper_source(
                q_es,
                QuestionType::Essay,
                QuestionContent::Essay(EssayContent { guide_html: None }),
                10.0,
                ItemResolution::Normal,
                None,
            ),
        ];
        let graded_at = Utc.timestamp_opt(1_700_000_000, 0).single();
        let answers = vec![
            make_ans(
                q_sa,
                AnswerPayload::Text {
                    text: "x".to_owned(),
                },
                Some(1.0),
                graded_at,
            ),
            make_ans(
                q_es,
                AnswerPayload::Text {
                    text: "   ".to_owned(),
                },
                None,
                None,
            ),
        ];
        let result = compute_session_result(&sources, &answers);
        assert_eq!(result.raw_score, 1.0);
        assert_eq!(result.max_score, 13.0);
        assert_eq!(result.pending_manual, 0);
        assert_eq!(
            result.scores.iter().map(|s| s.score).collect::<Vec<_>>(),
            vec![Some(1.0), Some(0.0)]
        );
    }

    #[test]
    fn compute_session_result_clears_stale_short_answer_score_when_key_changes() {
        let q_short = Uuid::new_v4();
        let a_short = Uuid::new_v4();
        let sources = vec![PaperSource {
            question_id: q_short,
            question_type: QuestionType::ShortAnswer,
            body_html: String::new(),
            content: short_content(vec!["x"], true, true),
            points: 3.0,
            position: Some(1),
            resolution: ItemResolution::Normal,
            override_content: None,
        }];
        let answers = vec![ExamAnswerForScoring {
            id: a_short,
            question_id: q_short,
            answer: AnswerPayload::Text {
                text: "y".to_owned(),
            },
            score: Some(3.0),
            graded_at: None,
        }];
        let result = compute_session_result(&sources, &answers);
        assert_eq!(result.pending_manual, 1);
        assert_eq!(result.raw_score, 0.0);
        assert_eq!(result.scores[0].score, None);
    }

    #[test]
    fn recovery_reason_requires_five_trimmed_chars_and_caps_at_300() {
        let err = assert_recovery_reason(Some("  abc ")).err();
        assert!(matches!(err, Some(ExamError::Platform(_))));
        assert_eq!(
            err.as_ref().map(ToString::to_string).as_deref(),
            Some("Alasan tindakan wajib diisi minimal 5 karakter")
        );

        let long = "a".repeat(350);
        let ok = assert_recovery_reason(Some(&long));
        assert_eq!(ok.ok().map(|s| s.len()), Some(300));
    }
}
