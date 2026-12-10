use std::collections::HashSet;

use serde_json::{Map, Value};

use crate::error::ExamError;
use crate::modules::questions::content::{
    BooleanAnswer, Choice, ChoiceKey, EssayContent, MultiKeyAnswer, MultipleChoiceContent,
    MultipleResponseContent, QuestionContent, QuestionType, ShortAnswerAnswer, ShortAnswerContent,
    SingleKeyAnswer, TrueFalseContent,
};
use crate::modules::questions::prepare::{has_html_content, sanitize_choices};
use crate::modules::questions::validate::{only_keys, read_answer, read_choices};
use crate::shared::html_sanitizer::sanitize_question_html;

fn mismatch_err(q_type: QuestionType) -> ExamError {
    ExamError::bad_request(format!(
        "Kunci pengganti tidak cocok untuk tipe soal {}",
        q_type.as_str()
    ))
}

fn effective_choices(
    obj: &Map<String, Value>,
    base_choices: &[Choice],
) -> Result<Vec<Choice>, ExamError> {
    if obj.contains_key("choices") {
        sanitize_choices(read_choices(obj)?)
    } else {
        Ok(base_choices.to_vec())
    }
}

fn override_mc(
    obj: &Map<String, Value>,
    base: &MultipleChoiceContent,
) -> Result<QuestionContent, ExamError> {
    only_keys(obj, &["choices", "answer"])?;
    let choices = effective_choices(obj, &base.choices)?;
    let ans = read_answer(obj)?;
    only_keys(ans, &["key"])?;
    let key = ans
        .get("key")
        .and_then(Value::as_str)
        .and_then(ChoiceKey::parse_key)
        .filter(|k| choices.iter().any(|c| c.key == *k))
        .ok_or_else(|| ExamError::bad_request("Kunci jawaban harus salah satu pilihan"))?;
    Ok(QuestionContent::MultipleChoice(MultipleChoiceContent {
        choices,
        answer: SingleKeyAnswer { key },
    }))
}

fn override_mr(
    obj: &Map<String, Value>,
    base: &MultipleResponseContent,
) -> Result<QuestionContent, ExamError> {
    only_keys(obj, &["choices", "answer"])?;
    let choices = effective_choices(obj, &base.choices)?;
    let ans = read_answer(obj)?;
    only_keys(ans, &["keys"])?;
    let raw_keys = ans
        .get("keys")
        .and_then(Value::as_array)
        .filter(|arr| !arr.is_empty())
        .ok_or_else(|| ExamError::bad_request("Pilih minimal satu kunci jawaban"))?;
    let mut seen = HashSet::new();
    let mut keys = Vec::new();
    for item in raw_keys {
        let key = item
            .as_str()
            .and_then(ChoiceKey::parse_key)
            .filter(|k| choices.iter().any(|c| c.key == *k))
            .ok_or_else(|| ExamError::bad_request("Kunci jawaban harus salah satu pilihan"))?;
        if seen.insert(key) {
            keys.push(key);
        }
    }
    Ok(QuestionContent::MultipleResponse(MultipleResponseContent {
        choices,
        answer: MultiKeyAnswer { keys },
    }))
}

fn override_tf(obj: &Map<String, Value>) -> Result<QuestionContent, ExamError> {
    only_keys(obj, &["answer"])?;
    let ans = read_answer(obj)?;
    only_keys(ans, &["value"])?;
    let value = ans
        .get("value")
        .and_then(Value::as_bool)
        .ok_or_else(|| ExamError::bad_request("Kunci jawaban harus benar atau salah"))?;
    Ok(QuestionContent::TrueFalse(TrueFalseContent {
        answer: BooleanAnswer { value },
    }))
}

fn optional_bool_field(
    ans: &Map<String, Value>,
    field: &str,
    default: bool,
) -> Result<bool, ExamError> {
    match ans.get(field) {
        None => Ok(default),
        Some(Value::Bool(flag)) => Ok(*flag),
        Some(_) => Err(mismatch_err(QuestionType::ShortAnswer)),
    }
}

fn override_short_answer(
    obj: &Map<String, Value>,
    base: &ShortAnswerContent,
) -> Result<QuestionContent, ExamError> {
    only_keys(obj, &["answer"])?;
    let ans = read_answer(obj)?;
    only_keys(ans, &["accepted", "ignoreCase", "ignoreHarakat"])?;
    let raw = ans
        .get("accepted")
        .and_then(Value::as_array)
        .ok_or_else(|| ExamError::bad_request("Isian singkat butuh minimal satu jawaban benar"))?;
    let mut accepted = Vec::new();
    for entry in raw {
        let text = entry.as_str().ok_or_else(|| {
            ExamError::bad_request("Isian singkat butuh minimal satu jawaban benar")
        })?;
        let trimmed = text.trim();
        if !trimmed.is_empty() {
            accepted.push(trimmed.to_owned());
        }
    }
    if accepted.is_empty() {
        return Err(ExamError::bad_request(
            "Isian singkat butuh minimal satu jawaban benar",
        ));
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

fn override_essay(obj: &Map<String, Value>) -> Result<QuestionContent, ExamError> {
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
) -> Result<QuestionContent, ExamError> {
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
