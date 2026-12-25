mod adjust_key;
mod manage;
mod questions;
mod read;
mod review;

use std::collections::HashMap;

use platform_core::audit_log::{AuditLogEntry, safe_write_audit};
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::exam_packages::domain::{
    ExamPackage, ExamPackageDetail, ExamPackageStatus, PackageEdit, assert_can_change,
    assert_editable,
};
use crate::modules::exam_packages::repo;
use crate::modules::questions::{NewQuestionInput, PaperSource, QuestionPin, find_pinned_versions};
use crate::shared::teacher_scope::{TeacherScope, TeacherScopeResult, has_permission};
use crate::state::ExamState;

pub(crate) use adjust_key::adjust_item_key;
pub(crate) use manage::{copy_package, create_package, delete_package, rename_package};
pub(crate) use questions::{
    add_question, remove_question, reorder_questions, take_questions, update_question,
};
pub(crate) use read::{get_package, get_package_print, get_package_question, list_packages};
pub(crate) use review::{approve_package, return_package, submit_package};

pub(crate) const MANAGE_ALL_PERM: &str = "exam-questions.manage-all";
pub(crate) const MAX_BODY_HTML_CHARS: usize = 20_000;

pub(crate) fn can_manage_all(user: &AuthenticatedUser) -> bool {
    has_permission(user, MANAGE_ALL_PERM)
}

pub(crate) fn ensure_visible(pkg: &ExamPackage, user: &AuthenticatedUser) -> Result<(), AppError> {
    let user_id = user.user_uuid()?;
    if can_manage_all(user)
        || pkg.created_by_id == user_id
        || matches!(
            pkg.status,
            ExamPackageStatus::Approved | ExamPackageStatus::Locked
        )
    {
        return Ok(());
    }
    Err(AppError::not_found("EXAM_PACKAGE_NOT_FOUND"))
}

pub(crate) async fn load_owned_editable(
    state: &ExamState,
    user: &AuthenticatedUser,
    package_id: Uuid,
) -> Result<(ExamPackageDetail, TeacherScopeResult, PackageEdit), AppError> {
    let pkg = repo::read::find_by_id(&state.pool, package_id)
        .await?
        .ok_or_else(|| AppError::not_found("EXAM_PACKAGE_NOT_FOUND"))?;
    let scope = TeacherScope::for_user(&*state.employee, &*state.academic, user).await?;
    scope.assert_covers(pkg.package.subject_id, pkg.package.grade_id)?;
    let user_id = user.user_uuid()?;
    assert_can_change(pkg.package.created_by_id, user_id, can_manage_all(user))?;
    let next = assert_editable(pkg.package.status)?;
    let edit = PackageEdit {
        expected: pkg.package.status,
        next,
    };
    Ok((pkg, scope, edit))
}

pub(crate) struct CopyTarget {
    pub(crate) package: Uuid,
    pub(crate) subject: Uuid,
    pub(crate) grade: Uuid,
    pub(crate) author_employee: Uuid,
    pub(crate) created_by_id: Uuid,
}

pub(crate) async fn build_question_copies(
    pool: &PgPool,
    source: &ExamPackageDetail,
    question_ids: &[Uuid],
    target: &CopyTarget,
) -> Result<Vec<NewQuestionInput>, AppError> {
    let pin_of: HashMap<Uuid, i32> = source
        .items
        .iter()
        .map(|i| (i.question_id, i.question_version))
        .collect();
    let mut pins = Vec::with_capacity(question_ids.len());
    for &question_id in question_ids {
        let number = *pin_of
            .get(&question_id)
            .ok_or_else(|| AppError::not_found("QUESTION_NOT_IN_SOURCE_PACKAGE"))?;
        pins.push(QuestionPin {
            question_id,
            number,
        });
    }
    let found: HashMap<Uuid, _> = find_pinned_versions(pool, &pins)
        .await?
        .into_iter()
        .map(|row| (row.question_id, row))
        .collect();
    let mut copies = Vec::with_capacity(pins.len());
    for pin in pins {
        let row = found
            .get(&pin.question_id)
            .ok_or_else(|| AppError::not_found("QUESTION_NOT_IN_SOURCE_PACKAGE"))?;
        copies.push(NewQuestionInput {
            package_id: target.package,
            subject_id: target.subject,
            grade_id: target.grade,
            author_employee_id: target.author_employee,
            question_type: row.question_type,
            created_by_id: target.created_by_id,
            body_html: row.body_html.clone(),
            content: row.content.clone(),
            points: row.points,
            copied_from_question_id: Some(pin.question_id),
            copied_from_version: Some(pin.number),
        });
    }
    Ok(copies)
}

pub(crate) async fn audit_package_action(
    state: &ExamState,
    actor_id: Uuid,
    action: &'static str,
    package_id: Uuid,
    metadata: Value,
) {
    safe_write_audit(
        &*state.audit_log,
        AuditLogEntry {
            user_id: Some(actor_id.to_string()),
            action: action.to_owned(),
            resource: "exam_package".to_owned(),
            resource_id: Some(package_id.to_string()),
            metadata: Some(metadata),
            ip_address: None,
            user_agent: None,
        },
    )
    .await;
}

pub async fn find_package_detail(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<ExamPackageDetail>, AppError> {
    repo::read::find_by_id(pool, id).await
}

pub async fn find_packages_by_ids(
    pool: &PgPool,
    ids: &[Uuid],
) -> Result<Vec<ExamPackageDetail>, AppError> {
    repo::read::find_by_ids(pool, ids).await
}

pub async fn find_package_status(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<ExamPackageStatus>, AppError> {
    repo::read::find_status(pool, id).await
}

pub async fn add_questions_atomic(
    pool: &PgPool,
    package_id: Uuid,
    edit: PackageEdit,
    questions: &[NewQuestionInput],
) -> Result<Option<ExamPackageDetail>, AppError> {
    repo::questions::add_questions(pool, package_id, edit, questions).await
}

pub async fn load_paper_sources_for_package(
    pool: &PgPool,
    package_id: Uuid,
) -> Result<Vec<PaperSource>, AppError> {
    repo::read::load_paper_sources(pool, package_id).await
}
