use service_kit::auth::AuthenticatedUser;
use service_kit::error::AppError;
use service_kit::pagination::NormalizedPagination;
use uuid::Uuid;

use super::access::{ensure_can_list, ensure_can_read_enrollment, ensure_can_record};
use super::decorate::decorate_attendances;
use super::domain::{parse_iso_date, resolve_enrollment_filter, validate_bulk_enrollment_ids};
use super::dto::{AttendanceBulkResultDto, AttendanceDto};
use super::repo::{self, AttendanceListSqlFilter};
use super::repo_bulk::{self, BulkAttendanceUpsertItem};
use crate::clients::enrollment_lookup::EnrollmentSearchQuery;
use crate::shared::types::AttendanceStatus;
use crate::state::AssessmentState;

#[derive(Debug, Clone, Default)]
pub(crate) struct AttendanceListFilter {
    pub enrollment: Option<Uuid>,
    pub schedule: Option<Uuid>,
    pub classroom: Option<Uuid>,
    pub semester: Option<Uuid>,
    pub student: Option<Uuid>,
    pub status: Option<AttendanceStatus>,
    pub date: Option<String>,
}

pub(crate) async fn list_attendances(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    filter: &AttendanceListFilter,
    page: NormalizedPagination,
) -> Result<(Vec<AttendanceDto>, i64), AppError> {
    ensure_can_list(state, user, filter).await?;
    find_attendances(state, filter, page).await
}

async fn find_attendances(
    state: &AssessmentState,
    filter: &AttendanceListFilter,
    page: NormalizedPagination,
) -> Result<(Vec<AttendanceDto>, i64), AppError> {
    let parsed_date = filter.date.as_deref().map(parse_iso_date).transpose()?;
    let scoped =
        filter.classroom.is_some() || filter.semester.is_some() || filter.student.is_some();
    let scoped_ids = if scoped {
        let rows = state
            .enrollments
            .search(&EnrollmentSearchQuery {
                student_id: filter.student,
                classroom_id: filter.classroom,
                semester_id: filter.semester,
                limit: None,
            })
            .await?;
        Some(rows.into_iter().map(|row| row.id).collect::<Vec<_>>())
    } else {
        None
    };
    let effective = resolve_enrollment_filter(filter.enrollment, scoped_ids.as_deref());
    let sql_filter = AttendanceListSqlFilter {
        enrollment_ids: effective.as_deref(),
        schedule_id: filter.schedule,
        status: filter.status,
        date: parsed_date,
    };
    let (rows, total) = repo::find_page(&state.pool, &sql_filter, page).await?;
    let decorated = decorate_attendances(state, rows).await?;
    Ok((decorated, total))
}

pub(crate) async fn list_my_attendances(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    mut filter: AttendanceListFilter,
    page: NormalizedPagination,
) -> Result<(Vec<AttendanceDto>, i64), AppError> {
    let user_uuid = user.user_uuid()?;
    let Some(student_id) = state.students.find_student_id_by_user_id(user_uuid).await? else {
        return Ok((Vec::new(), 0));
    };
    filter.student = Some(student_id);
    find_attendances(state, &filter, page).await
}

pub(crate) async fn get_attendance(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    id: Uuid,
) -> Result<AttendanceDto, AppError> {
    let row = repo::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("ATTENDANCE_NOT_FOUND"))?;
    ensure_can_read_enrollment(state, user, row.enrollment_id).await?;
    decorate_attendances(state, vec![row])
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| AppError::internal("missing decorated attendance"))
}

pub(crate) async fn bulk_upsert_attendances(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    date_raw: &str,
    schedule_id: Option<Uuid>,
    records: Vec<BulkAttendanceUpsertItem>,
) -> Result<AttendanceBulkResultDto, AppError> {
    let date = parse_iso_date(date_raw)?;
    let raw_ids: Vec<Uuid> = records.iter().map(|r| r.enrollment_id).collect();
    let unique_ids = validate_bulk_enrollment_ids(&raw_ids)?;
    let active_count = state.enrollments.count_active(&unique_ids).await?;
    let expected = i64::try_from(unique_ids.len()).unwrap_or(i64::MAX);
    if active_count != expected {
        return Err(AppError::bad_request("STUDENT_NOT_IN_CLASS"));
    }
    ensure_can_record(state, user, &unique_ids).await?;
    let saved = repo_bulk::bulk_upsert_tx(&state.pool, date, schedule_id, &records).await?;
    Ok(AttendanceBulkResultDto { saved })
}
