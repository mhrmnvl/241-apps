use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use uuid::Uuid;

use super::super::domain::RosterStudent;
use super::super::repo::RdmItemRow;
use crate::platform::enrollment_lookup::EnrollmentSearchQuery;
use crate::shared::types::AssessmentType;
use crate::state::AssessmentState;

const NOT_TEACHER_MESSAGE: &str =
    "Hanya guru pengampu mapel ini di kelas ini yang dapat mengisi template nilainya";

#[derive(Debug, Clone)]
pub(super) struct AssignmentMeta {
    pub classroom_id: Uuid,
    pub semester_id: Uuid,
    pub classroom_code: String,
    pub classroom_name: Option<String>,
    pub subject_name: String,
}

pub(super) async fn assert_teaches(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    teaching_assignment_id: Uuid,
) -> Result<(), AppError> {
    let user_id = user.user_uuid()?;
    let Some(employee_id) = state.hr.find_employee_id_by_user_id(user_id).await? else {
        return Err(AppError::forbidden(NOT_TEACHER_MESSAGE));
    };
    let teaches = state
        .academic
        .teaching_assignment_belongs_to(teaching_assignment_id, employee_id)
        .await?;
    if !teaches {
        return Err(AppError::forbidden(NOT_TEACHER_MESSAGE));
    }
    Ok(())
}

pub(super) async fn resolve_assignment_meta(
    state: &AssessmentState,
    teaching_assignment_id: Uuid,
) -> Result<AssignmentMeta, AppError> {
    let details = state
        .academic
        .list_teaching_assignments(&[teaching_assignment_id])
        .await?;
    let detail = details
        .into_iter()
        .find(|d| d.id == teaching_assignment_id)
        .ok_or_else(|| AppError::not_found("Penugasan mengajar tidak ditemukan"))?;
    Ok(AssignmentMeta {
        classroom_id: detail.classroom_id,
        semester_id: detail.semester_id,
        classroom_code: detail.classroom_code,
        classroom_name: detail.classroom_name,
        subject_name: detail.subject_name,
    })
}

pub(super) async fn load_active_roster(
    state: &AssessmentState,
    classroom_id: Uuid,
    semester_id: Uuid,
) -> Result<Vec<RosterStudent>, AppError> {
    let enrollments = state
        .enrollments
        .search(&EnrollmentSearchQuery {
            student_id: None,
            classroom_id: Some(classroom_id),
            semester_id: Some(semester_id),
            limit: None,
        })
        .await?;
    Ok(enrollments
        .into_iter()
        .filter(|e| e.status.as_deref() == Some("ACTIVE"))
        .map(|e| RosterStudent {
            enrollment_id: e.id,
            nis: e.student_nis,
            nisn: e.student_nisn,
            name: e.student_name.unwrap_or_default(),
        })
        .collect())
}

pub(super) fn build_sas_count_error(sas_type: AssessmentType, items: &[&RdmItemRow]) -> AppError {
    let mut names: Vec<&str> = items.iter().map(|item| item.name.as_str()).collect();
    names.sort_unstable();
    let label = if names.is_empty() {
        "-".to_owned()
    } else {
        names.join(", ")
    };
    AppError::bad_request(format!(
        "Template SAS membutuhkan tepat satu penilaian jenis {}; ditemukan {}: {label}",
        sas_type.as_str(),
        items.len()
    ))
}
