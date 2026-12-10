use std::collections::HashSet;

use serde_json::{Map, Value};

use crate::error::ExamError;
use crate::modules::questions::{AnswerPayload, ChoiceKey, QuestionContent, QuestionType};

pub const MAX_ANSWER_TEXT: usize = 20_000;
const INVALID_SHAPE_MESSAGE: &str = "Bentuk jawaban tidak sesuai dengan jenis soal";

fn bad_shape() -> ExamError {
    ExamError::bad_request(INVALID_SHAPE_MESSAGE)
}

fn only_key<'a>(obj: &'a Map<String, Value>, name: &str) -> Result<&'a Value, ExamError> {
    if obj.len() != 1 {
        return Err(bad_shape());
    }
    obj.get(name).ok_or_else(bad_shape)
}

fn allowed_choice_keys(content: &QuestionContent) -> HashSet<ChoiceKey> {
    match content {
        QuestionContent::MultipleChoice(mc) => mc.choices.iter().map(|c| c.key).collect(),
        QuestionContent::MultipleResponse(mr) => mr.choices.iter().map(|c| c.key).collect(),
        QuestionContent::TrueFalse(_)
        | QuestionContent::ShortAnswer(_)
        | QuestionContent::Essay(_) => HashSet::new(),
    }
}

fn parse_multi_keys(
    raw: &Value,
    allowed: &HashSet<ChoiceKey>,
) -> Result<Vec<ChoiceKey>, ExamError> {
    let arr = raw.as_array().ok_or_else(bad_shape)?;
    let mut keys = Vec::with_capacity(arr.len());
    let mut seen = HashSet::with_capacity(arr.len());
    for item in arr {
        let key = item
            .as_str()
            .and_then(ChoiceKey::parse_key)
            .filter(|k| allowed.contains(k))
            .ok_or_else(bad_shape)?;
        if !seen.insert(key) {
            return Err(bad_shape());
        }
        keys.push(key);
    }
    Ok(keys)
}

pub fn assert_answer_shape(
    q_type: QuestionType,
    content: &QuestionContent,
    answer: &Value,
) -> Result<AnswerPayload, ExamError> {
    let obj = answer.as_object().ok_or_else(bad_shape)?;
    match q_type {
        QuestionType::MultipleChoice => {
            let allowed = allowed_choice_keys(content);
            let key = only_key(obj, "key")?
                .as_str()
                .and_then(ChoiceKey::parse_key)
                .filter(|k| allowed.contains(k))
                .ok_or_else(bad_shape)?;
            Ok(AnswerPayload::Key { key })
        }
        QuestionType::MultipleResponse => {
            let allowed = allowed_choice_keys(content);
            let keys = parse_multi_keys(only_key(obj, "keys")?, &allowed)?;
            Ok(AnswerPayload::Keys { keys })
        }
        QuestionType::TrueFalse => {
            let value = only_key(obj, "value")?.as_bool().ok_or_else(bad_shape)?;
            Ok(AnswerPayload::Value { value })
        }
        QuestionType::ShortAnswer | QuestionType::Essay => {
            let text = only_key(obj, "text")?.as_str().ok_or_else(bad_shape)?;
            if text.chars().count() > MAX_ANSWER_TEXT {
                return Err(bad_shape());
            }
            Ok(AnswerPayload::Text {
                text: text.to_owned(),
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;
    use serde_json::json;

    use crate::modules::questions::{
        BooleanAnswer, Choice, ChoiceKey, EssayContent, MultiKeyAnswer, MultipleChoiceContent,
        MultipleResponseContent, ShortAnswerAnswer, ShortAnswerContent, SingleKeyAnswer,
        TrueFalseContent,
    };

    use super::*;

    fn mc() -> QuestionContent {
        QuestionContent::MultipleChoice(MultipleChoiceContent {
            choices: vec![
                Choice {
                    key: ChoiceKey::A,
                    html: "A".to_owned(),
                },
                Choice {
                    key: ChoiceKey::B,
                    html: "B".to_owned(),
                },
            ],
            answer: SingleKeyAnswer { key: ChoiceKey::A },
        })
    }

    fn mr() -> QuestionContent {
        QuestionContent::MultipleResponse(MultipleResponseContent {
            choices: vec![
                Choice {
                    key: ChoiceKey::A,
                    html: "A".to_owned(),
                },
                Choice {
                    key: ChoiceKey::B,
                    html: "B".to_owned(),
                },
                Choice {
                    key: ChoiceKey::C,
                    html: "C".to_owned(),
                },
            ],
            answer: MultiKeyAnswer {
                keys: vec![ChoiceKey::A, ChoiceKey::C],
            },
        })
    }

    #[test]
    fn accepts_valid_choice_and_boolean_shapes() -> Result<(), ExamError> {
        assert_eq!(
            assert_answer_shape(QuestionType::MultipleChoice, &mc(), &json!({"key": "B"}))?,
            AnswerPayload::Key { key: ChoiceKey::B }
        );
        assert_eq!(
            assert_answer_shape(
                QuestionType::MultipleResponse,
                &mr(),
                &json!({"keys": ["A", "C"]})
            )?,
            AnswerPayload::Keys {
                keys: vec![ChoiceKey::A, ChoiceKey::C]
            }
        );
        assert_eq!(
            assert_answer_shape(QuestionType::MultipleResponse, &mr(), &json!({"keys": []}))?,
            AnswerPayload::Keys { keys: vec![] }
        );
        let tf = QuestionContent::TrueFalse(TrueFalseContent {
            answer: BooleanAnswer { value: true },
        });
        assert_eq!(
            assert_answer_shape(QuestionType::TrueFalse, &tf, &json!({"value": false}))?,
            AnswerPayload::Value { value: false }
        );
        Ok(())
    }

    #[test]
    fn accepts_valid_short_answer_and_essay_shapes() -> Result<(), ExamError> {
        let sa = QuestionContent::ShortAnswer(ShortAnswerContent {
            answer: ShortAnswerAnswer {
                accepted: vec!["x".to_owned()],
                ignore_case: true,
                ignore_harakat: false,
            },
        });
        assert_eq!(
            assert_answer_shape(QuestionType::ShortAnswer, &sa, &json!({"text": "Jakarta"}))?,
            AnswerPayload::Text {
                text: "Jakarta".to_owned()
            }
        );
        let max_text = "a".repeat(MAX_ANSWER_TEXT);
        let es = QuestionContent::Essay(EssayContent { guide_html: None });
        assert_eq!(
            assert_answer_shape(QuestionType::Essay, &es, &json!({"text": max_text}))?,
            AnswerPayload::Text { text: max_text }
        );
        Ok(())
    }

    #[test]
    fn rejects_invalid_shapes_duplicate_keys_unknown_choice_and_oversized_text() {
        let cases = [
            (QuestionType::MultipleChoice, mc(), json!({"key": "D"})),
            (
                QuestionType::MultipleChoice,
                mc(),
                json!({"key": "A", "extra": 1}),
            ),
            (QuestionType::MultipleChoice, mc(), json!({"keys": ["A"]})),
            (QuestionType::MultipleChoice, mc(), json!("A")),
            (
                QuestionType::MultipleResponse,
                mr(),
                json!({"keys": ["A", "A"]}),
            ),
            (QuestionType::MultipleResponse, mr(), json!({"keys": ["E"]})),
            (
                QuestionType::TrueFalse,
                QuestionContent::TrueFalse(TrueFalseContent {
                    answer: BooleanAnswer { value: true },
                }),
                json!({"value": "true"}),
            ),
            (
                QuestionType::Essay,
                QuestionContent::Essay(EssayContent { guide_html: None }),
                json!({"text": "a".repeat(MAX_ANSWER_TEXT + 1)}),
            ),
        ];
        for (q_type, content, payload) in cases {
            let err = assert_answer_shape(q_type, &content, &payload).err();
            assert_eq!(
                err.as_ref().map(ExamError::status_code),
                Some(StatusCode::BAD_REQUEST)
            );
            assert_eq!(
                err.as_ref().map(ToString::to_string).as_deref(),
                Some("Bentuk jawaban tidak sesuai dengan jenis soal")
            );
        }
    }
}
