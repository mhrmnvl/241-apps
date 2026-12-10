use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use platform_core::patch::PatchField;
use uuid::Uuid;

use super::decorate::{decorate_attendances, to_plain_dto};
use super::domain::{parse_iso_date, resolve_enrollment_filter, validate_bulk_enrollment_ids};
use super::dtos::{AttendanceBulkResultDto, AttendanceDto};
use super::repo::{self, AttendanceListSqlFilter, ExistingAttendanceState};
use super::repo_bulk::{self, BulkAttendanceUpsertItem};
use crate::platform::enrollment_lookup::EnrollmentSearchQuery;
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

pub(crate) struct CreateAttendanceCmd {
    pub enrollment_id: Uuid,
    pub schedule_id: Option<Uuid>,
    pub date: String,
    pub status: AttendanceStatus,
    pub note: Option<String>,
}

pub(crate) async fn list_attendances(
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
    list_attendances(state, &filter, page).await
}

pub(crate) async fn get_attendance(
    state: &AssessmentState,
    id: Uuid,
) -> Result<AttendanceDto, AppError> {
    let row = repo::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found(format!("Attendance {id} not found")))?;
    decorate_attendances(state, vec![row])
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| AppError::internal("missing decorated attendance"))
}

pub(crate) async fn create_attendance(
    state: &AssessmentState,
    cmd: CreateAttendanceCmd,
) -> Result<AttendanceDto, AppError> {
    let date = parse_iso_date(&cmd.date)?;
    let enrollment = state.enrollments.find_summary(cmd.enrollment_id).await?;
    if enrollment.and_then(|e| e.status).as_deref() != Some("ACTIVE") {
        return Err(AppError::bad_request(
            "Enrollment not found or is not active",
        ));
    }
    let row = match repo::find_existing_key(&state.pool, cmd.enrollment_id, date, cmd.schedule_id)
        .await?
    {
        ExistingAttendanceState::Active => {
            return Err(AppError::conflict(
                "DUPLICATE_RECORD",
                "Attendance already recorded for this date",
            ));
        }
        ExistingAttendanceState::SoftDeleted(existing_id) => {
            repo::restore(&state.pool, existing_id, cmd.status, cmd.note.as_deref()).await?
        }
        ExistingAttendanceState::Missing => {
            repo::insert(
                &state.pool,
                cmd.enrollment_id,
                cmd.schedule_id,
                date,
                cmd.status,
                cmd.note.as_deref(),
            )
            .await?
        }
    };
    to_plain_dto(row)
}

pub(crate) async fn update_attendance(
    state: &AssessmentState,
    id: Uuid,
    status: Option<AttendanceStatus>,
    note: PatchField<String>,
) -> Result<AttendanceDto, AppError> {
    let row = repo::update(&state.pool, id, status, note)
        .await?
        .ok_or_else(|| AppError::not_found(format!("Attendance {id} not found")))?;
    to_plain_dto(row)
}

pub(crate) async fn delete_attendance(state: &AssessmentState, id: Uuid) -> Result<(), AppError> {
    if !repo::soft_delete(&state.pool, id).await? {
        return Err(AppError::not_found(format!("Attendance {id} not found")));
    }
    Ok(())
}

pub(crate) async fn bulk_upsert_attendances(
    state: &AssessmentState,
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
        return Err(AppError::bad_request(
            "Some enrollments were not found or are not active",
        ));
    }
    let saved = repo_bulk::bulk_upsert_tx(&state.pool, date, schedule_id, &records).await?;
    Ok(AttendanceBulkResultDto { saved })
}
