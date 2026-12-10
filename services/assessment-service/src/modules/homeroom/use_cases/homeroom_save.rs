use std::collections::HashSet;

use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::homeroom::access::{HomeroomScope, ensure_homeroom_access};
use crate::modules::homeroom::domain::{HOMEROOM_ENROLLMENT_LIMIT, validate_homeroom_save_inputs};
use crate::modules::homeroom::dtos::{HomeroomStudentInput, SaveHomeroomDataResponse};
use crate::modules::homeroom::repo::homeroom_records;
use crate::shared::signers::resolve_homeroom_semester;
use crate::state::AssessmentState;

pub(crate) async fn save_homeroom_data(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    classroom_id: Uuid,
    semester_id: Option<Uuid>,
    students: Vec<HomeroomStudentInput>,
) -> Result<SaveHomeroomDataResponse, AppError> {
    let semester = resolve_homeroom_semester(state.academic.as_ref(), semester_id).await?;
    ensure_homeroom_access(
        state,
        user,
        classroom_id,
        semester.id,
        HomeroomScope::Manage,
    )
    .await?;
    validate_homeroom_save_inputs(&students, semester.is_even)?;
    let enrollments = state
        .enrollments
        .list_by_classroom(
            classroom_id,
            Some(semester.id),
            Some(HOMEROOM_ENROLLMENT_LIMIT),
        )
        .await?;
    let enrolled: HashSet<Uuid> = enrollments.into_iter().map(|e| e.id).collect();
    if students
        .iter()
        .any(|s| !enrolled.contains(&s.enrollment_id))
    {
        return Err(AppError::bad_request(
            "Every student must be enrolled in this class for this semester",
        ));
    }
    homeroom_records::upsert_many_tx(&state.pool, &students).await?;
    Ok(SaveHomeroomDataResponse {
        saved: i64::try_from(students.len()).unwrap_or(i64::MAX),
    })
}
