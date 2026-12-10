use std::collections::HashSet;

use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use uuid::Uuid;

use super::decorate::{decorate_cards, decorate_one};
use crate::modules::report_cards::domain::validate_averages_ids;
use crate::modules::report_cards::dtos::{
    ReportCardAttendanceDto, ReportCardAverageDto, ReportCardDetailDto, ReportCardDto,
};
use crate::modules::report_cards::dtos_enrollment::ReportCardSummaryDto;
use crate::modules::report_cards::repo::queries as repo;
use crate::platform::enrollment_lookup::EnrollmentSearchQuery;
use crate::shared::grading_query::get_attendance_status_counts;
use crate::state::AssessmentState;

#[derive(Debug, Clone, Default)]
pub(crate) struct ReportCardListFilter {
    pub student_id: Option<Uuid>,
    pub classroom_id: Option<Uuid>,
    pub classroom_ids: Option<Vec<Uuid>>,
    pub semester_id: Option<Uuid>,
    pub is_published: Option<bool>,
}

fn not_found(id: Uuid) -> AppError {
    AppError::not_found(format!("ReportCard with ID {id} not found"))
}

pub(crate) async fn get_averages(
    state: &AssessmentState,
    enrollment_ids: &[Uuid],
) -> Result<Vec<ReportCardAverageDto>, AppError> {
    validate_averages_ids(enrollment_ids)?;
    repo::find_averages_by_enrollment_ids(&state.pool, enrollment_ids).await
}

async fn collect_by_classrooms(
    state: &AssessmentState,
    classroom_ids: &[Uuid],
) -> Result<Vec<Uuid>, AppError> {
    let mut seen_cls = HashSet::new();
    let mut seen_enr = HashSet::new();
    let mut ids = Vec::new();
    for &cid in classroom_ids {
        if !seen_cls.insert(cid) {
            continue;
        }
        for enr in state.enrollments.list_by_classroom(cid, None, None).await? {
            if seen_enr.insert(enr.id) {
                ids.push(enr.id);
            }
        }
    }
    Ok(ids)
}

async fn resolve_scoped_enrollment_ids(
    state: &AssessmentState,
    filter: &ReportCardListFilter,
) -> Result<Option<Vec<Uuid>>, AppError> {
    let resolved_semester = match filter.semester_id {
        Some(id) => Some(id),
        None => state
            .academic
            .find_active_semester()
            .await?
            .map(|sem| sem.id),
    };
    let has_search_filter =
        filter.student_id.is_some() || filter.classroom_id.is_some() || resolved_semester.is_some();
    if !has_search_filter {
        return match filter.classroom_ids.as_deref() {
            Some(cids) => Ok(Some(collect_by_classrooms(state, cids).await?)),
            None => Ok(None),
        };
    }
    let query = EnrollmentSearchQuery {
        student_id: filter.student_id,
        classroom_id: filter.classroom_id,
        semester_id: resolved_semester,
        limit: None,
    };
    let enrollments = state.enrollments.search(&query).await?;
    let ids = enrollments
        .into_iter()
        .filter(|enr| {
            filter
                .classroom_ids
                .as_ref()
                .is_none_or(|allowed| allowed.contains(&enr.classroom_id))
        })
        .map(|enr| enr.id)
        .collect();
    Ok(Some(ids))
}

pub(crate) async fn list_report_cards(
    state: &AssessmentState,
    filter: &ReportCardListFilter,
    page: NormalizedPagination,
) -> Result<(Vec<ReportCardDto>, i64, ReportCardSummaryDto), AppError> {
    let scoped = resolve_scoped_enrollment_ids(state, filter).await?;
    if scoped.as_ref().is_some_and(Vec::is_empty) {
        return Ok((Vec::new(), 0, ReportCardSummaryDto::default()));
    }
    let (rows, total, summary) =
        repo::list_report_cards(&state.pool, scoped.as_deref(), filter.is_published, page).await?;
    let decorated = decorate_cards(state, rows).await?;
    Ok((decorated, total, summary))
}

pub(crate) async fn list_my_report_cards(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    mut filter: ReportCardListFilter,
    page: NormalizedPagination,
) -> Result<(Vec<ReportCardDto>, i64, ReportCardSummaryDto), AppError> {
    let user_uuid = user.user_uuid()?;
    let Some(student_id) = state.students.find_student_id_by_user_id(user_uuid).await? else {
        return Ok((Vec::new(), 0, ReportCardSummaryDto::default()));
    };
    filter.student_id = Some(student_id);
    filter.is_published = Some(true);
    list_report_cards(state, &filter, page).await
}

pub(crate) async fn get_by_id(
    state: &AssessmentState,
    id: Uuid,
) -> Result<ReportCardDto, AppError> {
    let row = repo::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| not_found(id))?;
    decorate_one(state, row).await
}

pub(crate) async fn get_detail(
    state: &AssessmentState,
    id: Uuid,
) -> Result<ReportCardDetailDto, AppError> {
    let row = repo::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| not_found(id))?;
    let enrollment_id = row.enrollment_id;
    let (card, counts) = tokio::try_join!(
        decorate_one(state, row),
        get_attendance_status_counts(&state.pool, enrollment_id),
    )?;
    Ok(ReportCardDetailDto::from_card(
        card,
        ReportCardAttendanceDto {
            sick: counts.sick,
            excused: counts.excused,
            absent: counts.absent,
        },
    ))
}

pub(crate) async fn get_my_detail(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    id: Uuid,
) -> Result<ReportCardDetailDto, AppError> {
    let user_uuid = user.user_uuid()?;
    let Some(student_id) = state.students.find_student_id_by_user_id(user_uuid).await? else {
        return Err(not_found(id));
    };
    let row = repo::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| not_found(id))?;
    if !row.is_published {
        return Err(not_found(id));
    }
    let enrollment = state.enrollments.find_summary(row.enrollment_id).await?;
    if enrollment.is_none_or(|enr| enr.student_id != student_id) {
        return Err(not_found(id));
    }
    let enrollment_id = row.enrollment_id;
    let (card, counts) = tokio::try_join!(
        decorate_one(state, row),
        get_attendance_status_counts(&state.pool, enrollment_id),
    )?;
    Ok(ReportCardDetailDto::from_card(
        card,
        ReportCardAttendanceDto {
            sick: counts.sick,
            excused: counts.excused,
            absent: counts.absent,
        },
    ))
}
