use platform_core::auth::AuthenticatedUser;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_packages::domain::{
    ExamPackageDetail, MAX_TITLE_LENGTH, PACKAGE_CHANGED_MESSAGE, assert_can_change,
    assert_can_take_from, normalize_title,
};
use crate::modules::exam_packages::dtos::CreateExamPackageRequest;
use crate::modules::exam_packages::repo;
use crate::modules::exam_packages::repo::mutations::NewExamPackageInput;
use crate::modules::exam_packages::use_cases::{
    CopyTarget, build_question_copies, can_manage_all, load_owned_editable,
};
use crate::modules::questions::resolve_author;
use crate::shared::teacher_scope::{TeacherScope, TeacherScopeResult};
use crate::state::ExamState;

const KEPT_MESSAGE: &str = "Paket yang menunggu tinjauan atau sudah dijadwalkan tidak bisa dihapus";

pub(crate) async fn create_package(
    state: &ExamState,
    user: &AuthenticatedUser,
    req: CreateExamPackageRequest,
) -> Result<ExamPackageDetail, ExamError> {
    let title = normalize_title(&req.title)?;
    let scope = TeacherScope::for_user(&*state.hr, &*state.academic, user).await?;
    scope.assert_covers(req.subject_id, req.grade_id)?;
    let created_by_id = user.user_uuid()?;
    repo::mutations::create_package(
        &state.pool,
        &NewExamPackageInput {
            title,
            subject_id: req.subject_id,
            grade_id: req.grade_id,
            created_by_id,
        },
    )
    .await
}

pub(crate) async fn rename_package(
    state: &ExamState,
    user: &AuthenticatedUser,
    id: Uuid,
    title: &str,
) -> Result<ExamPackageDetail, ExamError> {
    let clean = normalize_title(title)?;
    let (_, _, edit) = load_owned_editable(state, user, id).await?;
    repo::mutations::rename_package(&state.pool, id, edit, &clean)
        .await?
        .ok_or_else(|| ExamError::conflict("PACKAGE_CONFLICT", PACKAGE_CHANGED_MESSAGE))
}

pub(crate) async fn delete_package(
    state: &ExamState,
    user: &AuthenticatedUser,
    id: Uuid,
) -> Result<(), ExamError> {
    let existing = repo::read::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| ExamError::not_found("Paket tidak ditemukan"))?;
    let user_id = user.user_uuid()?;
    assert_can_change(
        existing.package.created_by_id,
        user_id,
        can_manage_all(user),
    )?;
    if !repo::mutations::soft_delete_unscheduled(&state.pool, id).await? {
        return Err(ExamError::conflict("PACKAGE_LOCKED", KEPT_MESSAGE));
    }
    Ok(())
}

pub(crate) async fn copy_package(
    state: &ExamState,
    user: &AuthenticatedUser,
    id: Uuid,
) -> Result<ExamPackageDetail, ExamError> {
    let source = repo::read::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| ExamError::not_found("Paket tidak ditemukan"))?;
    let scope = TeacherScope::for_user(&*state.hr, &*state.academic, user).await?;
    scope.assert_covers(source.package.subject_id, source.package.grade_id)?;
    assert_can_take_from(source.package.status)?;

    let manage_all = scope == TeacherScopeResult::All;
    let author_employee_id = resolve_author(&*state.hr, user, manage_all, None).await?;
    let user_id = user.user_uuid()?;
    let question_ids: Vec<Uuid> = source.items.iter().map(|i| i.question_id).collect();
    let copies = build_question_copies(
        &state.pool,
        &source,
        &question_ids,
        &CopyTarget {
            package: Uuid::nil(),
            subject: source.package.subject_id,
            grade: source.package.grade_id,
            author_employee: author_employee_id,
            created_by: user_id,
        },
    )
    .await?;
    let title: String = format!("Salinan {}", source.package.title)
        .chars()
        .take(MAX_TITLE_LENGTH)
        .collect();
    repo::mutations::create_with_questions(
        &state.pool,
        &NewExamPackageInput {
            title,
            subject_id: source.package.subject_id,
            grade_id: source.package.grade_id,
            created_by_id: user_id,
        },
        &copies,
    )
    .await
}
