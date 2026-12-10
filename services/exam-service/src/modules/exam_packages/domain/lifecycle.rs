use serde_json::Value;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_packages::domain::{ExamPackageStatus, QuestionMarker};
use crate::modules::questions::QuestionType;

pub const MAX_PACKAGE_QUESTIONS: usize = 200;
pub const MAX_TITLE_LENGTH: usize = 200;
pub const PACKAGE_CHANGED_MESSAGE: &str = "Status paket sudah berubah, muat ulang";

use crate::modules::questions::ChoiceKey;

fn refuse_status(action: &str, status: ExamPackageStatus) -> ExamError {
    ExamError::conflict(
        "INVALID_PACKAGE_STATUS",
        format!(
            "Paket berstatus {} dan tidak bisa {action}",
            status.as_str()
        ),
    )
}

pub fn normalize_title(title: &str) -> Result<String, ExamError> {
    let trimmed = title.trim();
    if trimmed.is_empty() {
        return Err(ExamError::bad_request("Judul paket wajib diisi"));
    }
    if trimmed.chars().count() > MAX_TITLE_LENGTH {
        return Err(ExamError::bad_request("Judul paket maksimal 200 karakter"));
    }
    Ok(trimmed.to_owned())
}

pub const fn question_marker(copied_from: Option<Uuid>, current_version: i32) -> QuestionMarker {
    if copied_from.is_none() {
        QuestionMarker::New
    } else if current_version == 1 {
        QuestionMarker::Copied
    } else {
        QuestionMarker::Changed
    }
}

pub fn assert_editable(status: ExamPackageStatus) -> Result<ExamPackageStatus, ExamError> {
    match status {
        ExamPackageStatus::Draft | ExamPackageStatus::Returned => Ok(status),
        ExamPackageStatus::Approved => Ok(ExamPackageStatus::Draft),
        ExamPackageStatus::Submitted | ExamPackageStatus::Locked => {
            Err(refuse_status("diubah", status))
        }
    }
}

pub fn assert_can_submit(status: ExamPackageStatus, item_count: usize) -> Result<(), ExamError> {
    if !matches!(
        status,
        ExamPackageStatus::Draft | ExamPackageStatus::Returned
    ) {
        return Err(refuse_status("diajukan", status));
    }
    if item_count == 0 {
        return Err(ExamError::conflict(
            "EMPTY_PACKAGE",
            "Paket belum berisi soal",
        ));
    }
    Ok(())
}

pub fn assert_can_review(status: ExamPackageStatus) -> Result<(), ExamError> {
    if status != ExamPackageStatus::Submitted {
        return Err(refuse_status("ditinjau", status));
    }
    Ok(())
}

pub fn assert_can_schedule(status: ExamPackageStatus) -> Result<(), ExamError> {
    if !matches!(
        status,
        ExamPackageStatus::Approved | ExamPackageStatus::Locked
    ) {
        return Err(refuse_status("dijadwalkan", status));
    }
    Ok(())
}

pub fn assert_can_take_from(status: ExamPackageStatus) -> Result<(), ExamError> {
    if !matches!(
        status,
        ExamPackageStatus::Approved | ExamPackageStatus::Locked
    ) {
        return Err(refuse_status("dipakai untuk mengambil soal", status));
    }
    Ok(())
}

pub fn assert_can_change(
    author_id: Uuid,
    user_id: Uuid,
    can_manage_all: bool,
) -> Result<(), ExamError> {
    if author_id != user_id && !can_manage_all {
        return Err(ExamError::forbidden("Paket ini disusun guru lain"));
    }
    Ok(())
}

pub fn assert_not_own_review(author_id: Uuid, reviewer_id: Uuid) -> Result<(), ExamError> {
    if author_id == reviewer_id {
        return Err(ExamError::forbidden(
            "Anda tidak bisa menyetujui paket yang Anda susun sendiri",
        ));
    }
    Ok(())
}

fn keys_allowed(obj: &serde_json::Map<String, Value>, allowed: &[&str]) -> bool {
    obj.keys().all(|k| allowed.contains(&k.as_str()))
}

fn valid_mr_keys(ans: &serde_json::Map<String, Value>) -> bool {
    keys_allowed(ans, &["keys"])
        && ans
            .get("keys")
            .and_then(Value::as_array)
            .is_some_and(|arr| {
                !arr.is_empty()
                    && arr
                        .iter()
                        .all(|v| v.as_str().and_then(ChoiceKey::parse_key).is_some())
            })
}

fn valid_short_answer_override(ans: &serde_json::Map<String, Value>) -> bool {
    keys_allowed(ans, &["accepted", "ignoreCase", "ignoreHarakat"])
        && ans.get("ignoreCase").is_none_or(Value::is_boolean)
        && ans.get("ignoreHarakat").is_none_or(Value::is_boolean)
        && ans
            .get("accepted")
            .and_then(Value::as_array)
            .is_some_and(|arr| {
                !arr.is_empty()
                    && arr
                        .iter()
                        .all(|v| v.as_str().is_some_and(|s| !s.trim().is_empty()))
            })
}

pub fn assert_override_matches_type(
    q_type: QuestionType,
    override_content: &Value,
) -> Result<(), ExamError> {
    let err = || {
        ExamError::bad_request(format!(
            "Kunci pengganti tidak cocok untuk tipe soal {}",
            q_type.as_str()
        ))
    };
    let obj = override_content.as_object().ok_or_else(err)?;
    let ans = obj.get("answer").and_then(Value::as_object);
    let ok = match q_type {
        QuestionType::Essay => {
            keys_allowed(obj, &["guideHtml"])
                && matches!(obj.get("guideHtml"), Some(Value::Null | Value::String(_)))
        }
        QuestionType::MultipleChoice => {
            keys_allowed(obj, &["choices", "answer"])
                && ans.is_some_and(|a| {
                    keys_allowed(a, &["key"])
                        && a.get("key")
                            .and_then(Value::as_str)
                            .and_then(ChoiceKey::parse_key)
                            .is_some()
                })
        }
        QuestionType::MultipleResponse => {
            keys_allowed(obj, &["choices", "answer"]) && ans.is_some_and(valid_mr_keys)
        }
        QuestionType::TrueFalse => {
            keys_allowed(obj, &["answer"])
                && ans.is_some_and(|a| {
                    keys_allowed(a, &["value"]) && a.get("value").and_then(Value::as_bool).is_some()
                })
        }
        QuestionType::ShortAnswer => {
            keys_allowed(obj, &["answer"]) && ans.is_some_and(valid_short_answer_override)
        }
    };
    if !ok {
        return Err(err());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;
    use serde_json::json;
    use uuid::Uuid;

    use super::*;

    #[test]
    fn editable_status_transitions_match_legacy() {
        assert_eq!(
            assert_editable(ExamPackageStatus::Draft).ok(),
            Some(ExamPackageStatus::Draft)
        );
        assert_eq!(
            assert_editable(ExamPackageStatus::Returned).ok(),
            Some(ExamPackageStatus::Returned)
        );
        assert_eq!(
            assert_editable(ExamPackageStatus::Approved).ok(),
            Some(ExamPackageStatus::Draft)
        );
        for blocked in [ExamPackageStatus::Submitted, ExamPackageStatus::Locked] {
            let err = assert_editable(blocked).err();
            assert_eq!(
                err.as_ref().map(ExamError::status_code),
                Some(StatusCode::CONFLICT)
            );
            assert!(
                err.as_ref()
                    .is_some_and(|e| e.to_string().contains(blocked.as_str()))
            );
        }
    }

    #[test]
    fn submit_and_review_policies() {
        assert_eq!(
            assert_can_submit(ExamPackageStatus::Draft, 0)
                .err()
                .map(|e| e.to_string())
                .as_deref(),
            Some("Paket belum berisi soal")
        );
        assert!(assert_can_submit(ExamPackageStatus::Draft, 1).is_ok());
        assert!(assert_can_submit(ExamPackageStatus::Returned, 1).is_ok());
        for blocked in [
            ExamPackageStatus::Submitted,
            ExamPackageStatus::Approved,
            ExamPackageStatus::Locked,
        ] {
            assert_eq!(
                assert_can_submit(blocked, 1).err().map(|e| e.status_code()),
                Some(StatusCode::CONFLICT)
            );
        }

        assert!(assert_can_review(ExamPackageStatus::Submitted).is_ok());
        for blocked in [
            ExamPackageStatus::Draft,
            ExamPackageStatus::Returned,
            ExamPackageStatus::Approved,
            ExamPackageStatus::Locked,
        ] {
            assert_eq!(
                assert_can_review(blocked).err().map(|e| e.status_code()),
                Some(StatusCode::CONFLICT)
            );
        }
    }

    #[test]
    fn schedule_and_take_from_policies() {
        assert!(assert_can_schedule(ExamPackageStatus::Approved).is_ok());
        assert!(assert_can_schedule(ExamPackageStatus::Locked).is_ok());
        assert!(assert_can_take_from(ExamPackageStatus::Approved).is_ok());
        assert!(assert_can_take_from(ExamPackageStatus::Locked).is_ok());
        for blocked in [
            ExamPackageStatus::Draft,
            ExamPackageStatus::Submitted,
            ExamPackageStatus::Returned,
        ] {
            assert_eq!(
                assert_can_schedule(blocked).err().map(|e| e.status_code()),
                Some(StatusCode::CONFLICT)
            );
            assert_eq!(
                assert_can_take_from(blocked).err().map(|e| e.status_code()),
                Some(StatusCode::CONFLICT)
            );
        }
    }

    #[test]
    fn ownership_own_review_marker_and_title_policies() {
        let u1 = Uuid::new_v4();
        let u2 = Uuid::new_v4();
        assert!(assert_can_change(u1, u1, false).is_ok());
        assert!(assert_can_change(u1, u2, true).is_ok());
        assert_eq!(
            assert_can_change(u1, u2, false)
                .err()
                .map(|e| e.status_code()),
            Some(StatusCode::FORBIDDEN)
        );
        assert_eq!(
            assert_not_own_review(u1, u1).err().map(|e| e.status_code()),
            Some(StatusCode::FORBIDDEN)
        );
        assert!(assert_not_own_review(u1, u2).is_ok());
        assert_eq!(question_marker(None, 1), QuestionMarker::New);
        assert_eq!(question_marker(Some(u1), 1), QuestionMarker::Copied);
        assert_eq!(question_marker(Some(u1), 2), QuestionMarker::Changed);
        assert_eq!(
            normalize_title("  UTS Ganjil  ").ok().as_deref(),
            Some("UTS Ganjil")
        );
        assert!(normalize_title("   ").is_err());
        assert!(normalize_title(&"x".repeat(201)).is_err());
    }

    #[test]
    fn override_matches_each_question_type_and_rejects_mismatch() {
        let valid_cases = [
            (
                QuestionType::MultipleChoice,
                json!({ "answer": { "key": "A" } }),
            ),
            (
                QuestionType::MultipleResponse,
                json!({ "answer": { "keys": ["A", "B"] } }),
            ),
            (
                QuestionType::TrueFalse,
                json!({ "answer": { "value": false } }),
            ),
            (
                QuestionType::ShortAnswer,
                json!({ "answer": { "accepted": ["jkt"] } }),
            ),
            (QuestionType::Essay, json!({ "guideHtml": "<p>Rubrik</p>" })),
        ];
        for (q_type, payload) in valid_cases {
            assert!(assert_override_matches_type(q_type, &payload).is_ok());
        }
        assert_eq!(
            assert_override_matches_type(
                QuestionType::TrueFalse,
                &json!({ "answer": { "key": "A" } })
            )
            .err()
            .map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );
    }
}
