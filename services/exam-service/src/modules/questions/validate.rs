use std::collections::HashSet;

use platform_core::error::AppError;
use serde_json::{Map, Value};

use crate::modules::questions::content::{
    BooleanAnswer, Choice, ChoiceKey, EssayContent, MultiKeyAnswer, MultipleChoiceContent,
    MultipleResponseContent, QuestionContent, QuestionType, ShortAnswerAnswer, ShortAnswerContent,
    SingleKeyAnswer, TrueFalseContent,
};

const MIN_CHOICES: usize = 2;
const MAX_CHOICES: usize = 5;

pub(crate) fn only_keys(obj: &Map<String, Value>, allowed: &[&str]) -> Result<(), AppError> {
    if obj.keys().any(|k| !allowed.contains(&k.as_str())) {
        return Err(AppError::bad_request("QUESTION_CONTENT_MISMATCH"));
    }
    Ok(())
}

pub(crate) fn read_answer(obj: &Map<String, Value>) -> Result<&Map<String, Value>, AppError> {
    obj.get("answer")
        .and_then(Value::as_object)
        .ok_or_else(|| AppError::bad_request("FIELD_REQUIRED").with("field", "answerKey"))
}

pub(crate) fn read_choices(obj: &Map<String, Value>) -> Result<Vec<Choice>, AppError> {
    let arr = obj
        .get("choices")
        .and_then(Value::as_array)
        .ok_or_else(|| AppError::bad_request("FIELD_REQUIRED").with("field", "choices"))?;
    if arr.len() < MIN_CHOICES || arr.len() > MAX_CHOICES {
        return Err(AppError::bad_request("CHOICE_COUNT_OUT_OF_RANGE")
            .with("min", MIN_CHOICES)
            .with("max", MAX_CHOICES));
    }
    let mut seen = HashSet::new();
    let mut out = Vec::with_capacity(arr.len());
    for entry in arr {
        let rec = entry
            .as_object()
            .ok_or_else(|| AppError::bad_request("INVALID_CHOICE_KEY"))?;
        let key = rec
            .get("key")
            .and_then(Value::as_str)
            .and_then(ChoiceKey::parse_key)
            .ok_or_else(|| AppError::bad_request("INVALID_CHOICE_KEY"))?;
        let html = rec
            .get("html")
            .and_then(Value::as_str)
            .filter(|s| !s.trim().is_empty())
            .ok_or_else(|| AppError::bad_request("FIELD_REQUIRED").with("field", "choiceText"))?;
        if !seen.insert(key) {
            return Err(AppError::bad_request("DUPLICATE_CHOICE_KEY"));
        }
        out.push(Choice {
            key,
            html: html.to_owned(),
        });
    }
    Ok(out)
}

fn validate_multiple_choice(obj: &Map<String, Value>) -> Result<QuestionContent, AppError> {
    only_keys(obj, &["choices", "answer"])?;
    let choices = read_choices(obj)?;
    let key = read_answer(obj)?
        .get("key")
        .and_then(Value::as_str)
        .and_then(ChoiceKey::parse_key)
        .filter(|k| choices.iter().any(|c| c.key == *k))
        .ok_or_else(|| AppError::bad_request("ANSWER_KEY_NOT_A_CHOICE"))?;
    Ok(QuestionContent::MultipleChoice(MultipleChoiceContent {
        choices,
        answer: SingleKeyAnswer { key },
    }))
}

fn validate_multiple_response(obj: &Map<String, Value>) -> Result<QuestionContent, AppError> {
    only_keys(obj, &["choices", "answer"])?;
    let choices = read_choices(obj)?;
    let raw_keys = read_answer(obj)?
        .get("keys")
        .and_then(Value::as_array)
        .filter(|arr| !arr.is_empty())
        .ok_or_else(|| AppError::bad_request("NO_ANSWER_KEY"))?;
    let mut seen = HashSet::new();
    let mut keys = Vec::new();
    for item in raw_keys {
        let key = item
            .as_str()
            .and_then(ChoiceKey::parse_key)
            .filter(|k| choices.iter().any(|c| c.key == *k))
            .ok_or_else(|| AppError::bad_request("ANSWER_KEY_NOT_A_CHOICE"))?;
        if seen.insert(key) {
            keys.push(key);
        }
    }
    Ok(QuestionContent::MultipleResponse(MultipleResponseContent {
        choices,
        answer: MultiKeyAnswer { keys },
    }))
}

fn validate_short_answer(obj: &Map<String, Value>) -> Result<QuestionContent, AppError> {
    only_keys(obj, &["answer"])?;
    let ans = read_answer(obj)?;
    let raw = ans
        .get("accepted")
        .and_then(Value::as_array)
        .ok_or_else(|| AppError::bad_request("NO_ACCEPTED_ANSWER"))?;
    let mut accepted = Vec::new();
    for entry in raw {
        let text = entry
            .as_str()
            .ok_or_else(|| AppError::bad_request("NO_ACCEPTED_ANSWER"))?;
        let trimmed = text.trim();
        if !trimmed.is_empty() {
            accepted.push(trimmed.to_owned());
        }
    }
    if accepted.is_empty() {
        return Err(AppError::bad_request("NO_ACCEPTED_ANSWER"));
    }
    let ignore_case = ans.get("ignoreCase") != Some(&Value::Bool(false));
    let ignore_harakat = ans.get("ignoreHarakat") == Some(&Value::Bool(true));
    Ok(QuestionContent::ShortAnswer(ShortAnswerContent {
        answer: ShortAnswerAnswer {
            accepted,
            ignore_case,
            ignore_harakat,
        },
    }))
}

pub fn validate_question_content(
    q_type: QuestionType,
    content: &Value,
) -> Result<QuestionContent, AppError> {
    let obj = content
        .as_object()
        .ok_or_else(|| AppError::bad_request("FIELD_REQUIRED").with("field", "questionText"))?;
    match q_type {
        QuestionType::MultipleChoice => validate_multiple_choice(obj),
        QuestionType::MultipleResponse => validate_multiple_response(obj),
        QuestionType::TrueFalse => {
            only_keys(obj, &["answer"])?;
            let value = read_answer(obj)?
                .get("value")
                .and_then(Value::as_bool)
                .ok_or_else(|| AppError::bad_request("ANSWER_KEY_NOT_TRUE_FALSE"))?;
            Ok(QuestionContent::TrueFalse(TrueFalseContent {
                answer: BooleanAnswer { value },
            }))
        }
        QuestionType::ShortAnswer => validate_short_answer(obj),
        QuestionType::Essay => {
            only_keys(obj, &["guideHtml"])?;
            let guide_html = match obj.get("guideHtml") {
                None | Some(Value::Null) => None,
                Some(Value::String(s)) => Some(s.clone()),
                Some(_) => {
                    return Err(
                        AppError::bad_request("FIELD_INVALID").with("field", "gradingGuide")
                    );
                }
            };
            Ok(QuestionContent::Essay(EssayContent { guide_html }))
        }
    }
}
