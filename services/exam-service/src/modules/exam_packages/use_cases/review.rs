use std::collections::HashSet;

use platform_core::auth::AuthenticatedUser;
use serde_json::json;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_packages::domain::{
    ExamPackageDetail, ExamPackageStatus, MAX_PACKAGE_QUESTIONS, PACKAGE_CHANGED_MESSAGE,
    PackageQuestionNote, PackageReviewAction, assert_can_change, assert_can_review,
    assert_can_submit, assert_not_own_review,
};
use crate::modules::exam_packages::dtos::{
    ApproveExamPackageRequest, PackageQuestionNoteRequest, ReturnExamPackageRequest,
};
use crate::modules::exam_packages::repo;
use crate::modules::exam_packages::repo::mutations::NewReviewInput;
use crate::modules::exam_packages::use_cases::{audit_package_action, can_manage_all};
use crate::shared::teacher_scope::TeacherScope;
use crate::state::ExamState;

const MAX_NOTE_LENGTH: usize = 1000;

fn normalize_optional_note(note: Option<String>) -> Result<Option<String>, ExamError> {
    let Some(raw) = note else {
        return Ok(None);
    };
    if raw.chars().count() > MAX_NOTE_LENGTH {
        return Err(ExamError::bad_request("Catatan maksimal 1000 karakter"));
    }
    let trimmed = raw.trim();
    Ok((!trimmed.is_empty()).then(|| trimmed.to_owned()))
}

fn validate_question_notes(
    pkg: &ExamPackageDetail,
    raw_notes: Vec<PackageQuestionNoteRequest>,
) -> Result<Vec<PackageQuestionNote>, ExamError> {
    if raw_notes.len() > MAX_PACKAGE_QUESTIONS {
        return Err(ExamError::bad_request("Jumlah catatan soal melebihi batas"));
    }
    let in_package: HashSet<Uuid> = pkg.items.iter().map(|i| i.question_id).collect();
    let mut notes = Vec::with_capacity(raw_notes.len());
    for entry in raw_notes {
        if !in_package.contains(&entry.question_id) {
            return Err(ExamError::bad_request(
                "Catatan soal harus untuk soal di paket ini",
            ));
        }
        let q_note = entry.note.trim();
        if q_note.is_empty() || q_note.chars().count() > MAX_NOTE_LENGTH {
            return Err(ExamError::bad_request(
                "Catatan soal harus antara 1 sampai 1000 karakter",
            ));
        }
        notes.push(PackageQuestionNote {
            question_id: entry.question_id,
            note: q_note.to_owned(),
        });
    }
    Ok(notes)
}

pub(crate) async fn submit_package(
    state: &ExamState,
    user: &AuthenticatedUser,
    id: Uuid,
) -> Result<ExamPackageDetail, ExamError> {
    let pkg = repo::read::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| ExamError::not_found("Paket tidak ditemukan"))?;
    let scope = TeacherScope::for_user(&*state.hr, &*state.academic, user).await?;
    scope.assert_covers(pkg.package.subject_id, pkg.package.grade_id)?;
    let user_id = user.user_uuid()?;
    assert_can_change(pkg.package.created_by_id, user_id, can_manage_all(user))?;
    assert_can_submit(pkg.package.status, pkg.items.len())?;

    let moved = repo::mutations::transition_status(
        &state.pool,
        id,
        &[pkg.package.status],
        ExamPackageStatus::Submitted,
        &NewReviewInput {
            action: PackageReviewAction::Submit,
            by_user_id: user_id,
            note: None,
            question_notes: Vec::new(),
        },
    )
    .await?;
    if !moved {
        return Err(ExamError::conflict(
            "PACKAGE_CONFLICT",
            PACKAGE_CHANGED_MESSAGE,
        ));
    }
    repo::read::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| ExamError::not_found("Paket tidak ditemukan"))
}

pub(crate) async fn approve_package(
    state: &ExamState,
    user: &AuthenticatedUser,
    id: Uuid,
    req: ApproveExamPackageRequest,
) -> Result<ExamPackageDetail, ExamError> {
    let note = normalize_optional_note(req.note)?;
    let pkg = repo::read::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| ExamError::not_found("Paket tidak ditemukan"))?;
    assert_can_review(pkg.package.status)?;
    let user_id = user.user_uuid()?;
    assert_not_own_review(pkg.package.created_by_id, user_id)?;

    let target = if repo::read::has_schedules(&state.pool, id).await? {
        ExamPackageStatus::Locked
    } else {
        ExamPackageStatus::Approved
    };
    let moved = repo::mutations::transition_status(
        &state.pool,
        id,
        &[ExamPackageStatus::Submitted],
        target,
        &NewReviewInput {
            action: PackageReviewAction::Approve,
            by_user_id: user_id,
            note,
            question_notes: Vec::new(),
        },
    )
    .await?;
    if !moved {
        return Err(ExamError::conflict(
            "PACKAGE_CONFLICT",
            PACKAGE_CHANGED_MESSAGE,
        ));
    }
    let updated = repo::read::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| ExamError::not_found("Paket tidak ditemukan"))?;
    audit_package_action(
        state,
        user_id,
        "exam.package.approve",
        id,
        json!({ "packageId": id, "status": updated.package.status }),
    )
    .await;
    Ok(updated)
}

pub(crate) async fn return_package(
    state: &ExamState,
    user: &AuthenticatedUser,
    id: Uuid,
    req: ReturnExamPackageRequest,
) -> Result<ExamPackageDetail, ExamError> {
    let text = req.note.trim();
    if text.is_empty() {
        return Err(ExamError::bad_request("Catatan pengembalian wajib diisi"));
    }
    if text.chars().count() > MAX_NOTE_LENGTH {
        return Err(ExamError::bad_request("Catatan maksimal 1000 karakter"));
    }
    let pkg = repo::read::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| ExamError::not_found("Paket tidak ditemukan"))?;
    assert_can_review(pkg.package.status)?;
    let notes = validate_question_notes(&pkg, req.question_notes)?;
    let user_id = user.user_uuid()?;
    let note_count = notes.len();
    let moved = repo::mutations::transition_status(
        &state.pool,
        id,
        &[ExamPackageStatus::Submitted],
        ExamPackageStatus::Returned,
        &NewReviewInput {
            action: PackageReviewAction::Return,
            by_user_id: user_id,
            note: Some(text.to_owned()),
            question_notes: notes,
        },
    )
    .await?;
    if !moved {
        return Err(ExamError::conflict(
            "PACKAGE_CONFLICT",
            PACKAGE_CHANGED_MESSAGE,
        ));
    }
    let updated = repo::read::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| ExamError::not_found("Paket tidak ditemukan"))?;
    audit_package_action(
        state,
        user_id,
        "exam.package.return",
        id,
        json!({ "packageId": id, "questionNoteCount": note_count }),
    )
    .await;
    Ok(updated)
}
