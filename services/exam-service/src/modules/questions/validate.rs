use std::collections::HashSet;

use serde_json::{Map, Value};

use crate::error::ExamError;
use crate::modules::questions::content::{
    BooleanAnswer, Choice, ChoiceKey, EssayContent, MultiKeyAnswer, MultipleChoiceContent,
    MultipleResponseContent, QuestionContent, QuestionType, ShortAnswerAnswer, ShortAnswerContent,
    SingleKeyAnswer, TrueFalseContent,
};

const MIN_CHOICES: usize = 2;
const MAX_CHOICES: usize = 5;

pub(crate) fn only_keys(obj: &Map<String, Value>, allowed: &[&str]) -> Result<(), ExamError> {
    if obj.keys().any(|k| !allowed.contains(&k.as_str())) {
        return Err(ExamError::bad_request("Isi soal tidak sesuai jenis soal"));
    }
    Ok(())
}

pub(crate) fn read_answer(obj: &Map<String, Value>) -> Result<&Map<String, Value>, ExamError> {
    obj.get("answer")
        .and_then(Value::as_object)
        .ok_or_else(|| ExamError::bad_request("Kunci jawaban wajib diisi"))
}

pub(crate) fn read_choices(obj: &Map<String, Value>) -> Result<Vec<Choice>, ExamError> {
    let arr = obj
        .get("choices")
        .and_then(Value::as_array)
        .ok_or_else(|| ExamError::bad_request("Pilihan jawaban wajib diisi"))?;
    if arr.len() < MIN_CHOICES || arr.len() > MAX_CHOICES {
        return Err(ExamError::bad_request(format!(
            "Pilihan jawaban harus {MIN_CHOICES} sampai {MAX_CHOICES}"
        )));
    }
    let mut seen = HashSet::new();
    let mut out = Vec::with_capacity(arr.len());
    for entry in arr {
        let rec = entry
            .as_object()
            .ok_or_else(|| ExamError::bad_request("Kunci pilihan harus A sampai E"))?;
        let key = rec
            .get("key")
            .and_then(Value::as_str)
            .and_then(ChoiceKey::parse_key)
            .ok_or_else(|| ExamError::bad_request("Kunci pilihan harus A sampai E"))?;
        let html = rec
            .get("html")
            .and_then(Value::as_str)
            .filter(|s| !s.trim().is_empty())
            .ok_or_else(|| ExamError::bad_request("Isi pilihan jawaban wajib diisi"))?;
        if !seen.insert(key) {
            return Err(ExamError::bad_request("Kunci pilihan tidak boleh sama"));
        }
        out.push(Choice {
            key,
            html: html.to_owned(),
        });
    }
    Ok(out)
}

fn validate_multiple_choice(obj: &Map<String, Value>) -> Result<QuestionContent, ExamError> {
    only_keys(obj, &["choices", "answer"])?;
    let choices = read_choices(obj)?;
    let key = read_answer(obj)?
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

fn validate_multiple_response(obj: &Map<String, Value>) -> Result<QuestionContent, ExamError> {
    only_keys(obj, &["choices", "answer"])?;
    let choices = read_choices(obj)?;
    let raw_keys = read_answer(obj)?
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

fn validate_short_answer(obj: &Map<String, Value>) -> Result<QuestionContent, ExamError> {
    only_keys(obj, &["answer"])?;
    let ans = read_answer(obj)?;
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
) -> Result<QuestionContent, ExamError> {
    let obj = content
        .as_object()
        .ok_or_else(|| ExamError::bad_request("Isi soal wajib diisi"))?;
    match q_type {
        QuestionType::MultipleChoice => validate_multiple_choice(obj),
        QuestionType::MultipleResponse => validate_multiple_response(obj),
        QuestionType::TrueFalse => {
            only_keys(obj, &["answer"])?;
            let value = read_answer(obj)?
                .get("value")
                .and_then(Value::as_bool)
                .ok_or_else(|| ExamError::bad_request("Kunci jawaban harus benar atau salah"))?;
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
                    return Err(ExamError::bad_request(
                        "Pedoman penilaian harus berupa teks",
                    ));
                }
            };
            Ok(QuestionContent::Essay(EssayContent { guide_html }))
        }
    }
}
