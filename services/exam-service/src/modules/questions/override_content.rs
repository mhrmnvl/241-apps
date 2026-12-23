use std::collections::HashSet;

use platform_core::error::AppError;
use serde_json::{Map, Value};

use crate::modules::questions::content::{
    BooleanAnswer, Choice, ChoiceKey, EssayContent, MultiKeyAnswer, MultipleChoiceContent,
    MultipleResponseContent, QuestionContent, QuestionType, ShortAnswerAnswer, ShortAnswerContent,
    SingleKeyAnswer, TrueFalseContent,
};
use crate::modules::questions::prepare::{has_html_content, sanitize_choices};
use crate::modules::questions::validate::{only_keys, read_answer, read_choices};
use crate::shared::html_sanitizer::sanitize_question_html;

fn mismatch_err(q_type: QuestionType) -> AppError {
    AppError::bad_request("KEY_OVERRIDE_MISMATCH").with("questionType", q_type.as_str())
}

fn effective_choices(
    obj: &Map<String, Value>,
    base_choices: &[Choice],
) -> Result<Vec<Choice>, AppError> {
    if obj.contains_key("choices") {
        sanitize_choices(read_choices(obj)?)
    } else {
        Ok(base_choices.to_vec())
    }
}

fn override_mc(
    obj: &Map<String, Value>,
    base: &MultipleChoiceContent,
) -> Result<QuestionContent, AppError> {
    only_keys(obj, &["choices", "answer"])?;
    let choices = effective_choices(obj, &base.choices)?;
    let ans = read_answer(obj)?;
    only_keys(ans, &["key"])?;
    let key = ans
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

fn override_mr(
    obj: &Map<String, Value>,
    base: &MultipleResponseContent,
) -> Result<QuestionContent, AppError> {
    only_keys(obj, &["choices", "answer"])?;
    let choices = effective_choices(obj, &base.choices)?;
    let ans = read_answer(obj)?;
    only_keys(ans, &["keys"])?;
    let raw_keys = ans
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

fn override_tf(obj: &Map<String, Value>) -> Result<QuestionContent, AppError> {
    only_keys(obj, &["answer"])?;
    let ans = read_answer(obj)?;
    only_keys(ans, &["value"])?;
    let value = ans
        .get("value")
        .and_then(Value::as_bool)
        .ok_or_else(|| AppError::bad_request("ANSWER_KEY_NOT_TRUE_FALSE"))?;
    Ok(QuestionContent::TrueFalse(TrueFalseContent {
        answer: BooleanAnswer { value },
    }))
}

fn optional_bool_field(
    ans: &Map<String, Value>,
    field: &str,
    default: bool,
) -> Result<bool, AppError> {
    match ans.get(field) {
        None => Ok(default),
        Some(Value::Bool(flag)) => Ok(*flag),
        Some(_) => Err(mismatch_err(QuestionType::ShortAnswer)),
    }
}

fn override_short_answer(
    obj: &Map<String, Value>,
    base: &ShortAnswerContent,
) -> Result<QuestionContent, AppError> {
    only_keys(obj, &["answer"])?;
    let ans = read_answer(obj)?;
    only_keys(ans, &["accepted", "ignoreCase", "ignoreHarakat"])?;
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
    let ignore_case = optional_bool_field(ans, "ignoreCase", base.answer.ignore_case)?;
    let ignore_harakat = optional_bool_field(ans, "ignoreHarakat", base.answer.ignore_harakat)?;
    Ok(QuestionContent::ShortAnswer(ShortAnswerContent {
        answer: ShortAnswerAnswer {
            accepted,
            ignore_case,
            ignore_harakat,
        },
    }))
}

fn override_essay(obj: &Map<String, Value>) -> Result<QuestionContent, AppError> {
    only_keys(obj, &["guideHtml"])?;
    let guide_html = match obj.get("guideHtml") {
        Some(Value::Null) => None,
        Some(Value::String(raw)) => {
            let clean = sanitize_question_html(raw);
            has_html_content(&clean).then_some(clean)
        }
        _ => return Err(mismatch_err(QuestionType::Essay)),
    };
    Ok(QuestionContent::Essay(EssayContent { guide_html }))
}

pub fn prepare_key_override(
    q_type: QuestionType,
    base: &QuestionContent,
    override_value: &Value,
) -> Result<QuestionContent, AppError> {
    let obj = override_value
        .as_object()
        .ok_or_else(|| mismatch_err(q_type))?;
    match (q_type, base) {
        (QuestionType::MultipleChoice, QuestionContent::MultipleChoice(mc)) => override_mc(obj, mc),
        (QuestionType::MultipleResponse, QuestionContent::MultipleResponse(mr)) => {
            override_mr(obj, mr)
        }
        (QuestionType::TrueFalse, QuestionContent::TrueFalse(_)) => override_tf(obj),
        (QuestionType::ShortAnswer, QuestionContent::ShortAnswer(sa)) => {
            override_short_answer(obj, sa)
        }
        (QuestionType::Essay, QuestionContent::Essay(_)) => override_essay(obj),
        _ => Err(mismatch_err(q_type)),
    }
}
