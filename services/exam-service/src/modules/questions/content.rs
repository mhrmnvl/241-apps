use serde::{Deserialize, Serialize};
use serde_json::Value;
use utoipa::ToSchema;

use crate::error::ExamError;

pub use crate::modules::questions::prepare::{
    MAX_POINTS, MIN_POINTS, assert_valid_points, to_plain_summary,
};

pub const QUESTION_TYPES: [QuestionType; 5] = [
    QuestionType::MultipleChoice,
    QuestionType::MultipleResponse,
    QuestionType::TrueFalse,
    QuestionType::ShortAnswer,
    QuestionType::Essay,
];

pub const CHOICE_KEYS: [ChoiceKey; 5] = [
    ChoiceKey::A,
    ChoiceKey::B,
    ChoiceKey::C,
    ChoiceKey::D,
    ChoiceKey::E,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum QuestionType {
    MultipleChoice,
    MultipleResponse,
    TrueFalse,
    ShortAnswer,
    Essay,
}

impl QuestionType {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::MultipleChoice => "MULTIPLE_CHOICE",
            Self::MultipleResponse => "MULTIPLE_RESPONSE",
            Self::TrueFalse => "TRUE_FALSE",
            Self::ShortAnswer => "SHORT_ANSWER",
            Self::Essay => "ESSAY",
        }
    }

    pub fn parse_db(raw: &str) -> Result<Self, ExamError> {
        match raw {
            "MULTIPLE_CHOICE" => Ok(Self::MultipleChoice),
            "MULTIPLE_RESPONSE" => Ok(Self::MultipleResponse),
            "TRUE_FALSE" => Ok(Self::TrueFalse),
            "SHORT_ANSWER" => Ok(Self::ShortAnswer),
            "ESSAY" => Ok(Self::Essay),
            other => Err(ExamError::internal(format!(
                "invalid question type: {other}"
            ))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
pub enum ChoiceKey {
    A,
    B,
    C,
    D,
    E,
}

impl ChoiceKey {
    pub fn parse_key(raw: &str) -> Option<Self> {
        match raw {
            "A" => Some(Self::A),
            "B" => Some(Self::B),
            "C" => Some(Self::C),
            "D" => Some(Self::D),
            "E" => Some(Self::E),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Choice {
    pub key: ChoiceKey,
    pub html: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SingleKeyAnswer {
    pub key: ChoiceKey,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MultiKeyAnswer {
    pub keys: Vec<ChoiceKey>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BooleanAnswer {
    pub value: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ShortAnswerAnswer {
    pub accepted: Vec<String>,
    pub ignore_case: bool,
    pub ignore_harakat: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MultipleChoiceContent {
    pub choices: Vec<Choice>,
    pub answer: SingleKeyAnswer,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MultipleResponseContent {
    pub choices: Vec<Choice>,
    pub answer: MultiKeyAnswer,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TrueFalseContent {
    pub answer: BooleanAnswer,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ShortAnswerContent {
    pub answer: ShortAnswerAnswer,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EssayContent {
    pub guide_html: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(untagged)]
pub enum QuestionContent {
    MultipleChoice(MultipleChoiceContent),
    MultipleResponse(MultipleResponseContent),
    TrueFalse(TrueFalseContent),
    ShortAnswer(ShortAnswerContent),
    Essay(EssayContent),
}

impl QuestionContent {
    pub fn from_db_value(q_type: QuestionType, value: Value) -> Result<Self, ExamError> {
        let map_err = |err: serde_json::Error| {
            ExamError::internal(format!(
                "corrupt question content for {}: {err}",
                q_type.as_str()
            ))
        };
        match q_type {
            QuestionType::MultipleChoice => serde_json::from_value(value)
                .map(Self::MultipleChoice)
                .map_err(map_err),
            QuestionType::MultipleResponse => serde_json::from_value(value)
                .map(Self::MultipleResponse)
                .map_err(map_err),
            QuestionType::TrueFalse => serde_json::from_value(value)
                .map(Self::TrueFalse)
                .map_err(map_err),
            QuestionType::ShortAnswer => serde_json::from_value(value)
                .map(Self::ShortAnswer)
                .map_err(map_err),
            QuestionType::Essay => serde_json::from_value(value)
                .map(Self::Essay)
                .map_err(map_err),
        }
    }
}

pub fn apply_key_override(content: &QuestionContent, override_value: &Value) -> QuestionContent {
    let Some(patch) = override_value.as_object() else {
        return content.clone();
    };
    let Ok(Value::Object(mut merged)) = serde_json::to_value(content) else {
        return content.clone();
    };
    let base_answer = merged.get("answer").and_then(Value::as_object).cloned();
    for (key, val) in patch {
        merged.insert(key.clone(), val.clone());
    }
    if let (Some(mut ans), Some(patch_ans)) =
        (base_answer, patch.get("answer").and_then(Value::as_object))
    {
        for (key, val) in patch_ans {
            ans.insert(key.clone(), val.clone());
        }
        merged.insert("answer".to_owned(), Value::Object(ans));
    }
    let q_type = match content {
        QuestionContent::MultipleChoice(_) => QuestionType::MultipleChoice,
        QuestionContent::MultipleResponse(_) => QuestionType::MultipleResponse,
        QuestionContent::TrueFalse(_) => QuestionType::TrueFalse,
        QuestionContent::ShortAnswer(_) => QuestionType::ShortAnswer,
        QuestionContent::Essay(_) => QuestionType::Essay,
    };
    QuestionContent::from_db_value(q_type, Value::Object(merged))
        .unwrap_or_else(|_| content.clone())
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;
    use serde_json::json;

    use super::*;
    use crate::modules::questions::override_content::prepare_key_override;
    use crate::modules::questions::prepare::prepare_question;
    use crate::modules::questions::validate::validate_question_content;

    fn sample_choices(keys: &[&str]) -> Value {
        Value::Array(
            keys.iter()
                .map(|k| json!({ "key": k, "html": format!("<p>Pilihan {k}</p>") }))
                .collect(),
        )
    }

    #[test]
    fn validates_choice_and_true_false_content() {
        let mc = validate_question_content(
            QuestionType::MultipleChoice,
            &json!({ "choices": sample_choices(&["A", "B", "C", "D"]), "answer": { "key": "B" } }),
        );
        assert!(matches!(
            mc,
            Ok(QuestionContent::MultipleChoice(MultipleChoiceContent {
                answer: SingleKeyAnswer { key: ChoiceKey::B },
                ..
            }))
        ));
        let mr = validate_question_content(
            QuestionType::MultipleResponse,
            &json!({ "choices": sample_choices(&["A", "B", "C"]), "answer": { "keys": ["A", "C", "A"] } }),
        );
        assert!(matches!(
            mr,
            Ok(QuestionContent::MultipleResponse(MultipleResponseContent {
                answer: MultiKeyAnswer { keys },
                ..
            })) if keys == vec![ChoiceKey::A, ChoiceKey::C]
        ));
        let tf = validate_question_content(
            QuestionType::TrueFalse,
            &json!({ "answer": { "value": false } }),
        );
        assert_eq!(
            tf.ok(),
            Some(QuestionContent::TrueFalse(TrueFalseContent {
                answer: BooleanAnswer { value: false }
            }))
        );
    }

    #[test]
    fn validates_short_answer_and_essay_content() {
        let sa = validate_question_content(
            QuestionType::ShortAnswer,
            &json!({ "answer": { "accepted": ["Jakarta", "", "   ", " DKI Jakarta "] } }),
        );
        assert_eq!(
            sa.ok(),
            Some(QuestionContent::ShortAnswer(ShortAnswerContent {
                answer: ShortAnswerAnswer {
                    accepted: vec!["Jakarta".to_owned(), "DKI Jakarta".to_owned()],
                    ignore_case: true,
                    ignore_harakat: false,
                }
            }))
        );
        let essay = validate_question_content(
            QuestionType::Essay,
            &json!({ "guideHtml": "<p>Poin 1</p>" }),
        );
        assert_eq!(
            essay.ok(),
            Some(QuestionContent::Essay(EssayContent {
                guide_html: Some("<p>Poin 1</p>".to_owned())
            }))
        );
        assert_eq!(
            validate_question_content(QuestionType::Essay, &json!({})).ok(),
            Some(QuestionContent::Essay(EssayContent { guide_html: None }))
        );
    }

    #[test]
    fn rejects_invalid_content_shapes_and_mismatched_keys() {
        let err = validate_question_content(
            QuestionType::MultipleChoice,
            &json!({ "choices": sample_choices(&["A", "B"]), "answer": { "key": "C" } }),
        )
        .err();
        assert_eq!(
            err.as_ref().map(ToString::to_string).as_deref(),
            Some("Kunci jawaban harus salah satu pilihan")
        );

        assert!(
            validate_question_content(
                QuestionType::MultipleChoice,
                &json!({ "choices": sample_choices(&["A"]), "answer": { "key": "A" } }),
            )
            .is_err()
        );
        assert!(
            validate_question_content(
                QuestionType::MultipleChoice,
                &json!({ "choices": sample_choices(&["A", "A", "B"]), "answer": { "key": "A" } }),
            )
            .is_err()
        );
        assert!(
            validate_question_content(
                QuestionType::MultipleResponse,
                &json!({ "choices": sample_choices(&["A", "B"]), "answer": { "keys": [] } }),
            )
            .is_err()
        );
        assert!(
            validate_question_content(
                QuestionType::ShortAnswer,
                &json!({ "answer": { "accepted": ["   "] } }),
            )
            .is_err()
        );
        assert!(
            validate_question_content(
                QuestionType::Essay,
                &json!({ "answer": { "value": true } }),
            )
            .is_err()
        );
        assert!(
            validate_question_content(QuestionType::TrueFalse, &json!({ "guideHtml": null }))
                .is_err()
        );
    }

    #[test]
    fn prepare_question_sanitizes_body_and_choices() -> Result<(), ExamError> {
        let prepared = prepare_question(
            QuestionType::MultipleChoice,
            "<p onclick=\"x()\">Soal<script>alert(1)</script></p>",
            &json!({
                "choices": [
                    { "key": "A", "html": "<p>Satu</p><script>x</script>" },
                    { "key": "B", "html": "<p onmouseover=\"x()\">Dua</p>" }
                ],
                "answer": { "key": "B" }
            }),
        )?;
        assert_eq!(prepared.body_html, "<p>Soal</p>");
        assert_eq!(
            prepared.content,
            QuestionContent::MultipleChoice(MultipleChoiceContent {
                choices: vec![
                    Choice {
                        key: ChoiceKey::A,
                        html: "<p>Satu</p>".to_owned(),
                    },
                    Choice {
                        key: ChoiceKey::B,
                        html: "<p>Dua</p>".to_owned(),
                    },
                ],
                answer: SingleKeyAnswer { key: ChoiceKey::B },
            })
        );
        Ok(())
    }

    #[test]
    fn prepare_question_handles_blank_media_latex_and_essay_guide() {
        let empty_body = prepare_question(
            QuestionType::TrueFalse,
            "<p dir=\"auto\"></p><p>&nbsp; </p>",
            &json!({ "answer": { "value": true } }),
        );
        assert_eq!(
            empty_body.err().map(|e| e.to_string()).as_deref(),
            Some("Isi soal wajib diisi")
        );
        assert!(
            prepare_question(
                QuestionType::TrueFalse,
                "<p><img data-file-id=\"3d2a9b2e-6a4f-4b1c-9d0e-1f2a3b4c5d6e\"></p>",
                &json!({ "answer": { "value": true } }),
            )
            .is_ok()
        );
        assert!(
            prepare_question(
                QuestionType::TrueFalse,
                "<p><span data-latex=\"x^2\"></span></p>",
                &json!({ "answer": { "value": true } }),
            )
            .is_ok()
        );
        let blank_guide = prepare_question(
            QuestionType::Essay,
            "<p>Jelaskan</p>",
            &json!({ "guideHtml": "<p></p>" }),
        );
        assert_eq!(
            blank_guide.ok().map(|p| p.content),
            Some(QuestionContent::Essay(EssayContent { guide_html: None }))
        );
    }

    #[test]
    fn validates_points_bounds() {
        assert!(assert_valid_points(0.25).is_ok());
        assert!(assert_valid_points(100.0).is_ok());
        assert_eq!(
            assert_valid_points(0.0).err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );
        assert!(assert_valid_points(100.01).is_err());
        assert!(assert_valid_points(f64::NAN).is_err());
        assert!(assert_valid_points(f64::INFINITY).is_err());
    }

    #[test]
    fn apply_key_override_merges_partial_answer_preserving_choices_and_flags() {
        let mc = QuestionContent::MultipleChoice(MultipleChoiceContent {
            choices: vec![
                Choice {
                    key: ChoiceKey::A,
                    html: "<p>A</p>".to_owned(),
                },
                Choice {
                    key: ChoiceKey::B,
                    html: "<p>B</p>".to_owned(),
                },
            ],
            answer: SingleKeyAnswer { key: ChoiceKey::A },
        });
        let merged_mc = apply_key_override(&mc, &json!({ "answer": { "key": "B" } }));
        assert_eq!(
            merged_mc,
            QuestionContent::MultipleChoice(MultipleChoiceContent {
                choices: vec![
                    Choice {
                        key: ChoiceKey::A,
                        html: "<p>A</p>".to_owned(),
                    },
                    Choice {
                        key: ChoiceKey::B,
                        html: "<p>B</p>".to_owned(),
                    },
                ],
                answer: SingleKeyAnswer { key: ChoiceKey::B },
            })
        );

        let sa = QuestionContent::ShortAnswer(ShortAnswerContent {
            answer: ShortAnswerAnswer {
                accepted: vec!["jakarta".to_owned()],
                ignore_case: true,
                ignore_harakat: true,
            },
        });
        let merged_sa = apply_key_override(&sa, &json!({ "answer": { "accepted": ["jkt"] } }));
        assert_eq!(
            merged_sa,
            QuestionContent::ShortAnswer(ShortAnswerContent {
                answer: ShortAnswerAnswer {
                    accepted: vec!["jkt".to_owned()],
                    ignore_case: true,
                    ignore_harakat: true,
                }
            })
        );
    }

    #[test]
    fn plain_summary_strips_html_and_truncates_on_word_boundary() {
        assert_eq!(
            to_plain_summary("<p>Halo&nbsp; <strong>dunia</strong></p>", 160),
            "Halo dunia"
        );
        assert_eq!(
            to_plain_summary("<p>satu dua tiga empat</p>", 10),
            "satu dua…"
        );
        assert_eq!(to_plain_summary("<p>abcdefghijklmno</p>", 5), "abcde…");
    }

    fn base_mc() -> QuestionContent {
        QuestionContent::MultipleChoice(MultipleChoiceContent {
            choices: vec![
                Choice {
                    key: ChoiceKey::A,
                    html: "<p>A</p>".to_owned(),
                },
                Choice {
                    key: ChoiceKey::B,
                    html: "<p>B</p>".to_owned(),
                },
                Choice {
                    key: ChoiceKey::C,
                    html: "<p>C</p>".to_owned(),
                },
            ],
            answer: SingleKeyAnswer { key: ChoiceKey::A },
        })
    }

    #[test]
    fn prepare_key_override_handles_mc_partial_and_sanitization() -> Result<(), ExamError> {
        let mc_partial = prepare_key_override(
            QuestionType::MultipleChoice,
            &base_mc(),
            &json!({ "answer": { "key": "B" } }),
        )?;
        assert!(matches!(
            mc_partial,
            QuestionContent::MultipleChoice(MultipleChoiceContent {
                ref choices,
                answer: SingleKeyAnswer { key: ChoiceKey::B },
            }) if choices.len() == 3
        ));
        let mc_sanitized = prepare_key_override(
            QuestionType::MultipleChoice,
            &base_mc(),
            &json!({
                "choices": [
                    { "key": "A", "html": "<p onclick=\"x()\">A<script>alert(1)</script></p>" },
                    { "key": "B", "html": "<p>B</p>" }
                ],
                "answer": { "key": "A" }
            }),
        )?;
        assert!(matches!(
            mc_sanitized,
            QuestionContent::MultipleChoice(MultipleChoiceContent { ref choices, .. })
                if choices[0].html == "<p>A</p>"
        ));
        Ok(())
    }

    #[test]
    fn prepare_key_override_deduplicates_mr_keys() -> Result<(), ExamError> {
        let mr_base = QuestionContent::MultipleResponse(MultipleResponseContent {
            choices: vec![
                Choice {
                    key: ChoiceKey::A,
                    html: "<p>A</p>".to_owned(),
                },
                Choice {
                    key: ChoiceKey::B,
                    html: "<p>B</p>".to_owned(),
                },
            ],
            answer: MultiKeyAnswer {
                keys: vec![ChoiceKey::A],
            },
        });
        let mr_dedup = prepare_key_override(
            QuestionType::MultipleResponse,
            &mr_base,
            &json!({ "answer": { "keys": ["B", "A", "B"] } }),
        )?;
        assert!(matches!(
            mr_dedup,
            QuestionContent::MultipleResponse(MultipleResponseContent {
                answer: MultiKeyAnswer { keys },
                ..
            }) if keys == vec![ChoiceKey::B, ChoiceKey::A]
        ));
        Ok(())
    }

    #[test]
    fn prepare_key_override_handles_tf_short_answer_and_essay_sanitization() -> Result<(), ExamError>
    {
        let tf_base = QuestionContent::TrueFalse(TrueFalseContent {
            answer: BooleanAnswer { value: true },
        });
        assert_eq!(
            prepare_key_override(
                QuestionType::TrueFalse,
                &tf_base,
                &json!({ "answer": { "value": false } }),
            )?,
            QuestionContent::TrueFalse(TrueFalseContent {
                answer: BooleanAnswer { value: false }
            })
        );
        let sa_base = QuestionContent::ShortAnswer(ShortAnswerContent {
            answer: ShortAnswerAnswer {
                accepted: vec!["jakarta".to_owned()],
                ignore_case: false,
                ignore_harakat: true,
            },
        });
        assert_eq!(
            prepare_key_override(
                QuestionType::ShortAnswer,
                &sa_base,
                &json!({ "answer": { "accepted": [" jkt ", ""] } }),
            )?,
            QuestionContent::ShortAnswer(ShortAnswerContent {
                answer: ShortAnswerAnswer {
                    accepted: vec!["jkt".to_owned()],
                    ignore_case: false,
                    ignore_harakat: true,
                }
            })
        );
        let essay_base = QuestionContent::Essay(EssayContent { guide_html: None });
        assert_eq!(
            prepare_key_override(
                QuestionType::Essay,
                &essay_base,
                &json!({ "guideHtml": "<p onclick=\"evil()\">Rubrik<script>x</script></p>" }),
            )?,
            QuestionContent::Essay(EssayContent {
                guide_html: Some("<p>Rubrik</p>".to_owned())
            })
        );
        Ok(())
    }

    #[test]
    fn prepare_key_override_rejects_extra_keys_and_invalid_mc_choices() {
        let mc = base_mc();
        let bad = [
            json!({ "answer": { "key": "A" }, "extra": true }),
            json!({ "answer": { "key": "A", "bogus": 1 } }),
            json!({ "answer": { "key": "E" } }),
            json!({ "choices": [], "answer": { "key": "A" } }),
            json!({
                "choices": [
                    { "key": "A", "html": "<script>x</script>" },
                    { "key": "B", "html": "<p>B</p>" }
                ],
                "answer": { "key": "B" }
            }),
        ];
        for payload in bad {
            assert_eq!(
                prepare_key_override(QuestionType::MultipleChoice, &mc, &payload)
                    .err()
                    .map(|e| e.status_code()),
                Some(StatusCode::BAD_REQUEST)
            );
        }
    }

    #[test]
    fn prepare_key_override_rejects_bad_short_answer_and_essay_overrides() {
        let sa = QuestionContent::ShortAnswer(ShortAnswerContent {
            answer: ShortAnswerAnswer {
                accepted: vec!["jakarta".to_owned()],
                ignore_case: true,
                ignore_harakat: false,
            },
        });
        let essay = QuestionContent::Essay(EssayContent { guide_html: None });
        for payload in [
            json!({ "answer": { "accepted": ["jkt"], "ignoreCase": null } }),
            json!({ "answer": { "accepted": ["jkt"], "ignoreHarakat": "yes" } }),
        ] {
            assert_eq!(
                prepare_key_override(QuestionType::ShortAnswer, &sa, &payload)
                    .err()
                    .map(|e| e.status_code()),
                Some(StatusCode::BAD_REQUEST)
            );
        }
        for payload in [
            json!({ "guideHtml": "<p>ok</p>", "extra": 1 }),
            json!({ "guideHtml": 123 }),
        ] {
            assert_eq!(
                prepare_key_override(QuestionType::Essay, &essay, &payload)
                    .err()
                    .map(|e| e.status_code()),
                Some(StatusCode::BAD_REQUEST)
            );
        }
    }
}
