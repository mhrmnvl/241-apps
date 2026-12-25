use std::collections::HashSet;

use platform_core::error::Refusal;
use serde_json::{Value, json};

use crate::modules::question_imports::domain::TypeCounts;
use crate::modules::question_imports::domain::inline_latex::text_to_html;
use crate::modules::questions::{Choice, QuestionType};

pub(crate) fn count_warnings(counts: &TypeCounts) -> Vec<Refusal> {
    let types = [
        QuestionType::MultipleChoice,
        QuestionType::MultipleResponse,
        QuestionType::TrueFalse,
        QuestionType::ShortAnswer,
        QuestionType::Essay,
    ];
    let mut warnings = Vec::new();
    for q_type in types {
        let standard = TypeCounts::STANDARD.get(q_type);
        let actual = counts.get(q_type);
        if standard == 0 || actual == standard {
            continue;
        }
        warnings.push(
            Refusal::new("QUESTION_COUNT_DIFFERS")
                .with("importSection", q_type)
                .with("actual", actual)
                .with("standard", standard),
        );
    }
    warnings
}

pub(crate) fn parse_question_type(raw: &str) -> Option<QuestionType> {
    match raw.trim().to_lowercase().as_str() {
        "pg" => Some(QuestionType::MultipleChoice),
        "pg kompleks" => Some(QuestionType::MultipleResponse),
        "benar/salah" => Some(QuestionType::TrueFalse),
        "isian" => Some(QuestionType::ShortAnswer),
        "uraian" => Some(QuestionType::Essay),
        _ => None,
    }
}

pub(crate) fn parse_points(text: &str) -> Result<f64, Refusal> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Ok(1.0);
    }
    let normalized = trimmed.replace(',', ".");
    let parsed = normalized
        .parse::<f64>()
        .map_err(|_| Refusal::new("POINTS_NOT_A_NUMBER"))?;
    if !parsed.is_finite() {
        return Err(Refusal::new("POINTS_NOT_A_NUMBER"));
    }
    Ok(parsed)
}

pub(crate) fn build_import_content(
    q_type: QuestionType,
    choices: &[Choice],
    key: &str,
    ignore_harakat: bool,
) -> Result<Value, Refusal> {
    let key = key.trim();
    match q_type {
        QuestionType::MultipleChoice => Ok(json!({
            "choices": choices,
            "answer": { "key": key.to_ascii_uppercase() }
        })),
        QuestionType::MultipleResponse => {
            let mut seen = HashSet::new();
            let keys: Vec<String> = key
                .split(|c: char| c.is_whitespace() || c == ',' || c == ';')
                .filter(|part| !part.is_empty())
                .map(str::to_ascii_uppercase)
                .filter(|part| seen.insert(part.clone()))
                .collect();
            Ok(json!({
                "choices": choices,
                "answer": { "keys": keys }
            }))
        }
        QuestionType::TrueFalse => match key.to_lowercase().as_str() {
            "benar" | "true" | "ya" => Ok(json!({ "answer": { "value": true } })),
            "salah" | "false" | "tidak" => Ok(json!({ "answer": { "value": false } })),
            _ => Err(Refusal::new("ANSWER_KEY_NOT_TRUE_FALSE")),
        },
        QuestionType::ShortAnswer => {
            let accepted: Vec<String> = key
                .split('|')
                .map(str::trim)
                .filter(|part| !part.is_empty())
                .map(str::to_owned)
                .collect();
            Ok(json!({
                "answer": {
                    "accepted": accepted,
                    "ignoreCase": true,
                    "ignoreHarakat": ignore_harakat
                }
            }))
        }
        QuestionType::Essay => {
            let guide = if key.is_empty() {
                Value::Null
            } else {
                Value::String(text_to_html(key))
            };
            Ok(json!({ "guideHtml": guide }))
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::modules::questions::ChoiceKey;

    fn differs(q_type: QuestionType, actual: usize, standard: usize) -> Refusal {
        Refusal::new("QUESTION_COUNT_DIFFERS")
            .with("importSection", q_type)
            .with("actual", actual)
            .with("standard", standard)
    }

    #[test]
    fn count_warnings_matches_school_standard_counts() {
        assert_eq!(count_warnings(&TypeCounts::STANDARD), []);
        let below = TypeCounts {
            multiple_choice: 18,
            ..TypeCounts::STANDARD
        };
        assert_eq!(
            count_warnings(&below),
            vec![differs(QuestionType::MultipleChoice, 18, 20)]
        );

        let above = TypeCounts {
            multiple_choice: 25,
            ..TypeCounts::STANDARD
        };
        assert_eq!(
            count_warnings(&above),
            vec![differs(QuestionType::MultipleChoice, 25, 20)]
        );

        let short_answers = TypeCounts {
            short_answer: 3,
            ..TypeCounts::STANDARD
        };
        assert_eq!(count_warnings(&short_answers), []);

        assert_eq!(
            count_warnings(&TypeCounts::default()),
            vec![
                differs(QuestionType::MultipleChoice, 0, 20),
                differs(QuestionType::MultipleResponse, 0, 10),
                differs(QuestionType::TrueFalse, 0, 10),
                differs(QuestionType::Essay, 0, 5),
            ]
        );
    }

    #[test]
    fn parses_question_types_and_points() {
        assert_eq!(
            parse_question_type("PG"),
            Some(QuestionType::MultipleChoice)
        );
        assert_eq!(
            parse_question_type("pg kompleks"),
            Some(QuestionType::MultipleResponse)
        );
        assert_eq!(
            parse_question_type("Benar/Salah"),
            Some(QuestionType::TrueFalse)
        );
        assert_eq!(
            parse_question_type("isian"),
            Some(QuestionType::ShortAnswer)
        );
        assert_eq!(parse_question_type("URAIAN"), Some(QuestionType::Essay));
        assert_eq!(parse_question_type("Pilgan"), None);
        assert_eq!(parse_points(""), Ok(1.0));
        assert_eq!(parse_points("1,5"), Ok(1.5));
        assert_eq!(
            parse_points("abc"),
            Err(Refusal::new("POINTS_NOT_A_NUMBER"))
        );
    }

    #[test]
    fn builds_choice_and_boolean_import_content() {
        let choices = vec![
            Choice {
                key: ChoiceKey::A,
                html: "<p>1</p>".to_owned(),
            },
            Choice {
                key: ChoiceKey::B,
                html: "<p>2</p>".to_owned(),
            },
        ];
        assert_eq!(
            build_import_content(QuestionType::MultipleChoice, &choices, " b ", false),
            Ok(json!({
                "choices": [{ "key": "A", "html": "<p>1</p>" }, { "key": "B", "html": "<p>2</p>" }],
                "answer": { "key": "B" }
            }))
        );
        assert_eq!(
            build_import_content(QuestionType::MultipleResponse, &choices, "a, b; a", false),
            Ok(json!({
                "choices": [{ "key": "A", "html": "<p>1</p>" }, { "key": "B", "html": "<p>2</p>" }],
                "answer": { "keys": ["A", "B"] }
            }))
        );
        assert_eq!(
            build_import_content(QuestionType::TrueFalse, &[], "Benar", false),
            Ok(json!({ "answer": { "value": true } }))
        );
        assert_eq!(
            build_import_content(QuestionType::TrueFalse, &[], "tidak", false),
            Ok(json!({ "answer": { "value": false } }))
        );
        assert_eq!(
            build_import_content(QuestionType::TrueFalse, &[], "mungkin", false),
            Err(Refusal::new("ANSWER_KEY_NOT_TRUE_FALSE"))
        );
    }

    #[test]
    fn builds_short_answer_and_essay_import_content() {
        assert_eq!(
            build_import_content(
                QuestionType::ShortAnswer,
                &[],
                "Jakarta | DKI Jakarta | ",
                true,
            ),
            Ok(json!({
                "answer": {
                    "accepted": ["Jakarta", "DKI Jakarta"],
                    "ignoreCase": true,
                    "ignoreHarakat": true
                }
            }))
        );
        assert_eq!(
            build_import_content(QuestionType::Essay, &[], "", false),
            Ok(json!({ "guideHtml": null }))
        );
        assert_eq!(
            build_import_content(QuestionType::Essay, &[], "Hitung $x^2$", false),
            Ok(
                json!({ "guideHtml": "<p dir=\"auto\">Hitung <span data-latex=\"x^2\">x^2</span></p>" })
            )
        );
    }
}
