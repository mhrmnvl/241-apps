use std::collections::HashMap;

use platform_core::auth::AuthenticatedUser;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_packages::domain::{
    ExamPackagePrintView, ExamPackageSummary, ExamPackageView, PackageItemView, PackagePrintItem,
    question_marker,
};
use crate::modules::exam_packages::dtos::ExamPackageQuery;
use crate::modules::exam_packages::repo;
use crate::modules::exam_packages::repo::list::PackageListFilter;
use crate::modules::exam_packages::use_cases::{can_manage_all, ensure_visible};
use crate::modules::questions::{
    ItemResolution, QuestionDetail, QuestionPin, apply_key_override, find_pinned_versions,
    find_question_by_id, to_plain_summary,
};
use crate::state::ExamState;

const DEFAULT_PAGE_LIMIT: i64 = 10;
const MAX_PAGE_LIMIT: i64 = 1000;
const MAX_SEARCH_LENGTH: usize = 100;
const SUMMARY_LIMIT: usize = 160;

pub struct PaginatedPackages {
    pub data: Vec<ExamPackageSummary>,
    pub total: i64,
    pub page: i64,
    pub limit: i64,
}

pub(crate) async fn list_packages(
    state: &ExamState,
    user: &AuthenticatedUser,
    query: ExamPackageQuery,
) -> Result<PaginatedPackages, ExamError> {
    if query
        .search
        .as_deref()
        .is_some_and(|s| s.chars().count() > MAX_SEARCH_LENGTH)
    {
        return Err(ExamError::bad_request("Pencarian maksimal 100 karakter"));
    }
    let page = query.page.unwrap_or(1).max(1);
    let limit = query
        .limit
        .unwrap_or(DEFAULT_PAGE_LIMIT)
        .clamp(1, MAX_PAGE_LIMIT);
    let offset = (page - 1).saturating_mul(limit);
    let visible_to = if can_manage_all(user) {
        None
    } else {
        Some(user.user_uuid()?)
    };
    let filter = PackageListFilter {
        visible_to,
        subject_id: query.subject_id,
        grade_id: query.grade_id,
        status: query.status,
        search: query.search,
        limit,
        offset,
    };
    let (data, total) = repo::list::find_all(&state.pool, &filter).await?;
    Ok(PaginatedPackages {
        data,
        total,
        page,
        limit,
    })
}

pub(crate) async fn get_package(
    state: &ExamState,
    user: &AuthenticatedUser,
    id: Uuid,
) -> Result<ExamPackageView, ExamError> {
    let found = repo::read::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| ExamError::not_found("Paket tidak ditemukan"))?;
    ensure_visible(&found.package, user)?;

    let pins: Vec<QuestionPin> = found
        .items
        .iter()
        .map(|i| QuestionPin {
            question_id: i.question_id,
            number: i.question_version,
        })
        .collect();
    let by_key: HashMap<(Uuid, i32), _> = find_pinned_versions(&state.pool, &pins)
        .await?
        .into_iter()
        .map(|row| ((row.question_id, row.number), row))
        .collect();
    let reviews = repo::read::list_reviews(&state.pool, id).await?;

    let mut items = Vec::with_capacity(found.items.len());
    for item in found.items {
        let row = by_key
            .get(&(item.question_id, item.question_version))
            .ok_or_else(|| ExamError::not_found("Versi soal pada paket tidak ditemukan"))?;
        items.push(PackageItemView {
            question_id: item.question_id,
            question_version: item.question_version,
            position: item.position,
            question_type: row.question_type,
            marker: question_marker(row.copied_from_question_id, row.current_version),
            summary: to_plain_summary(&row.body_html, SUMMARY_LIMIT),
            points: row.points,
        });
    }
    Ok(ExamPackageView {
        package: found.package,
        items,
        reviews,
    })
}

pub(crate) async fn get_package_print(
    state: &ExamState,
    user: &AuthenticatedUser,
    id: Uuid,
) -> Result<ExamPackagePrintView, ExamError> {
    let found = repo::read::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| ExamError::not_found("Paket tidak ditemukan"))?;
    ensure_visible(&found.package, user)?;

    let pins: Vec<QuestionPin> = found
        .items
        .iter()
        .map(|i| QuestionPin {
            question_id: i.question_id,
            number: i.question_version,
        })
        .collect();
    let by_key: HashMap<(Uuid, i32), _> = find_pinned_versions(&state.pool, &pins)
        .await?
        .into_iter()
        .map(|row| ((row.question_id, row.number), row))
        .collect();

    let mut items = Vec::with_capacity(found.items.len());
    for item in found.items {
        let row = by_key
            .get(&(item.question_id, item.question_version))
            .ok_or_else(|| ExamError::not_found("Versi soal pada paket tidak ditemukan"))?;
        let content = match (item.resolution, item.override_content.as_ref()) {
            (ItemResolution::KeyOverride, Some(patch)) => apply_key_override(&row.content, patch),
            _ => row.content.clone(),
        };
        items.push(PackagePrintItem {
            question_id: item.question_id,
            question_version: item.question_version,
            position: item.position,
            question_type: row.question_type,
            body_html: row.body_html.clone(),
            content,
            points: row.points,
            resolution: item.resolution,
        });
    }
    Ok(ExamPackagePrintView {
        package: found.package,
        items,
    })
}

pub(crate) async fn get_package_question(
    state: &ExamState,
    user: &AuthenticatedUser,
    package_id: Uuid,
    question_id: Uuid,
) -> Result<QuestionDetail, ExamError> {
    let pkg = repo::read::find_by_id(&state.pool, package_id)
        .await?
        .ok_or_else(|| ExamError::not_found("Paket tidak ditemukan"))?;
    ensure_visible(&pkg.package, user)?;

    let question = find_question_by_id(&state.pool, question_id).await?;
    match question {
        Some(q) if q.package_id == package_id => Ok(q),
        _ => Err(ExamError::not_found("Soal tidak ditemukan di paket ini")),
    }
}
