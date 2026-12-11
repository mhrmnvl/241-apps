use std::collections::HashSet;

use platform_core::auth::AuthenticatedUser;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_packages::domain::{
    ExamPackageDetail, MAX_PACKAGE_QUESTIONS, PACKAGE_CHANGED_MESSAGE, assert_can_take_from,
};
use crate::modules::exam_packages::dtos::{
    AddPackageQuestionRequest, ReorderPackageQuestionsRequest, TakePackageQuestionsRequest,
    UpdatePackageQuestionRequest,
};
use crate::modules::exam_packages::repo;
use crate::modules::exam_packages::use_cases::{
    CopyTarget, MAX_BODY_HTML_CHARS, build_question_copies, load_owned_editable,
};
use crate::modules::questions::{
    NewQuestionInput, VersionFields, assert_valid_points, find_question_by_id, prepare_question,
    resolve_author,
};
use crate::shared::teacher_scope::TeacherScopeResult;
use crate::state::ExamState;

fn validate_body_len(body_html: &str) -> Result<(), ExamError> {
    let len = body_html.chars().count();
    if len == 0 || len > MAX_BODY_HTML_CHARS {
        return Err(ExamError::bad_request(
            "Isi soal harus antara 1 sampai 20000 karakter",
        ));
    }
    Ok(())
}

pub(crate) async fn add_question(
    state: &ExamState,
    user: &AuthenticatedUser,
    package_id: Uuid,
    req: AddPackageQuestionRequest,
) -> Result<ExamPackageDetail, ExamError> {
    validate_body_len(&req.body_html)?;
    assert_valid_points(req.points)?;
    let (pkg, scope, edit) = load_owned_editable(state, user, package_id).await?;
    let manage_all = scope == TeacherScopeResult::All;
    let author_employee_id =
        resolve_author(&*state.hr, user, manage_all, req.author_employee_id).await?;
    let prepared = prepare_question(req.question_type, &req.body_html, &req.content)?;
    let user_id = user.user_uuid()?;

    let input = NewQuestionInput {
        package_id,
        subject_id: pkg.package.subject_id,
        grade_id: pkg.package.grade_id,
        author_employee_id,
        question_type: req.question_type,
        created_by_id: user_id,
        body_html: prepared.body_html,
        content: prepared.content,
        points: req.points,
        copied_from_question_id: None,
        copied_from_version: None,
    };
    repo::questions::add_questions(&state.pool, package_id, edit, &[input])
        .await?
        .ok_or_else(|| ExamError::conflict("PACKAGE_CONFLICT", PACKAGE_CHANGED_MESSAGE))
}

pub(crate) async fn update_question(
    state: &ExamState,
    user: &AuthenticatedUser,
    package_id: Uuid,
    question_id: Uuid,
    req: UpdatePackageQuestionRequest,
) -> Result<ExamPackageDetail, ExamError> {
    if req.body_html.is_none() && req.content.is_none() && req.points.is_none() {
        return Err(ExamError::bad_request("Tidak ada yang diubah"));
    }
    if let Some(ref html) = req.body_html {
        validate_body_len(html)?;
    }
    if let Some(points) = req.points {
        assert_valid_points(points)?;
    }
    let (_, _, edit) = load_owned_editable(state, user, package_id).await?;
    let question = find_question_by_id(&state.pool, question_id)
        .await?
        .filter(|q| q.package_id == package_id)
        .ok_or_else(|| ExamError::not_found("Soal tidak ditemukan di paket ini"))?;

    let raw_body = req
        .body_html
        .as_deref()
        .unwrap_or(&question.current.body_html);
    let raw_content = match req.content {
        Some(value) => value,
        None => serde_json::to_value(&question.current.content)
            .map_err(|err| ExamError::internal(format!("serialize question content: {err}")))?,
    };
    let prepared = prepare_question(question.question_type, raw_body, &raw_content)?;
    let fields = VersionFields {
        body_html: prepared.body_html,
        content: prepared.content,
        points: req.points.unwrap_or(question.current.points),
    };
    let user_id = user.user_uuid()?;
    repo::questions::change_question(
        &state.pool,
        package_id,
        edit,
        question_id,
        question.revision,
        &fields,
        user_id,
    )
    .await?
    .ok_or_else(|| ExamError::conflict("PACKAGE_CONFLICT", PACKAGE_CHANGED_MESSAGE))
}

pub(crate) async fn remove_question(
    state: &ExamState,
    user: &AuthenticatedUser,
    package_id: Uuid,
    question_id: Uuid,
) -> Result<ExamPackageDetail, ExamError> {
    let (pkg, _, edit) = load_owned_editable(state, user, package_id).await?;
    if !pkg.items.iter().any(|i| i.question_id == question_id) {
        return Err(ExamError::not_found("Soal tidak ditemukan di paket ini"));
    }
    repo::questions::remove_question(&state.pool, package_id, edit, question_id)
        .await?
        .ok_or_else(|| ExamError::conflict("PACKAGE_CONFLICT", PACKAGE_CHANGED_MESSAGE))
}

pub(crate) async fn reorder_questions(
    state: &ExamState,
    user: &AuthenticatedUser,
    package_id: Uuid,
    req: ReorderPackageQuestionsRequest,
) -> Result<ExamPackageDetail, ExamError> {
    if req.question_ids.is_empty() || req.question_ids.len() > MAX_PACKAGE_QUESTIONS {
        return Err(ExamError::bad_request(
            "Urutan harus memuat semua soal paket, masing-masing satu kali",
        ));
    }
    let (pkg, _, edit) = load_owned_editable(state, user, package_id).await?;
    let current: HashSet<Uuid> = pkg.items.iter().map(|i| i.question_id).collect();
    let unique: HashSet<Uuid> = req.question_ids.iter().copied().collect();
    if req.question_ids.len() != current.len()
        || unique.len() != req.question_ids.len()
        || !req.question_ids.iter().all(|id| current.contains(id))
    {
        return Err(ExamError::bad_request(
            "Urutan harus memuat semua soal paket, masing-masing satu kali",
        ));
    }
    repo::reorder::reorder_questions(&state.pool, package_id, edit, &req.question_ids)
        .await?
        .ok_or_else(|| ExamError::conflict("PACKAGE_CONFLICT", PACKAGE_CHANGED_MESSAGE))
}

pub(crate) async fn take_questions(
    state: &ExamState,
    user: &AuthenticatedUser,
    target_id: Uuid,
    req: TakePackageQuestionsRequest,
) -> Result<ExamPackageDetail, ExamError> {
    if target_id == req.source_package_id {
        return Err(ExamError::bad_request(
            "Paket asal harus berbeda dari paket tujuan",
        ));
    }
    if req.question_ids.is_empty() || req.question_ids.len() > MAX_PACKAGE_QUESTIONS {
        return Err(ExamError::bad_request("Pilih minimal satu soal"));
    }
    let unique: HashSet<Uuid> = req.question_ids.iter().copied().collect();
    if unique.len() != req.question_ids.len() {
        return Err(ExamError::bad_request("Soal yang sama dipilih dua kali"));
    }

    let (target, scope, edit) = load_owned_editable(state, user, target_id).await?;
    let source = repo::read::find_by_id(&state.pool, req.source_package_id)
        .await?
        .ok_or_else(|| ExamError::not_found("Paket tidak ditemukan"))?;
    if source.package.subject_id != target.package.subject_id
        || source.package.grade_id != target.package.grade_id
    {
        return Err(ExamError::bad_request(
            "Paket asal harus memiliki mapel dan tingkat yang sama dengan paket ini",
        ));
    }
    assert_can_take_from(source.package.status)?;

    let manage_all = scope == TeacherScopeResult::All;
    let author_employee_id = resolve_author(&*state.hr, user, manage_all, None).await?;
    let user_id = user.user_uuid()?;
    let copies = build_question_copies(
        &state.pool,
        &source,
        &req.question_ids,
        &CopyTarget {
            package: target_id,
            subject: target.package.subject_id,
            grade: target.package.grade_id,
            author_employee: author_employee_id,
            created_by: user_id,
        },
    )
    .await?;
    repo::questions::add_questions(&state.pool, target_id, edit, &copies)
        .await?
        .ok_or_else(|| ExamError::conflict("PACKAGE_CONFLICT", PACKAGE_CHANGED_MESSAGE))
}
