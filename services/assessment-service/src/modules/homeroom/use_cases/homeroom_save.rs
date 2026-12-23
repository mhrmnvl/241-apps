use std::collections::HashSet;

use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::homeroom::access::{HomeroomScope, ensure_homeroom_access};
use crate::modules::homeroom::domain::{HOMEROOM_ENROLLMENT_LIMIT, validate_homeroom_save_inputs};
use crate::modules::homeroom::dtos::{HomeroomStudentInput, SaveHomeroomDataResponse};
use crate::modules::homeroom::dtos_final::{ClassroomLockResultDto, ClassroomUnlockResultDto};
use crate::modules::homeroom::repo::homeroom_records;
use crate::modules::report_cards::use_cases::publish_bulk;
use crate::shared::classroom_lock::ensure_enrollments_unlocked;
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
    let enrollment_ids: Vec<Uuid> = enrollments.iter().map(|e| e.id).collect();
    ensure_enrollments_unlocked(state, &enrollment_ids).await?;
    let enrolled: HashSet<Uuid> = enrollment_ids.into_iter().collect();
    if students
        .iter()
        .any(|s| !enrolled.contains(&s.enrollment_id))
    {
        return Err(AppError::bad_request(
            "Ada siswa yang tidak terdaftar di kelas ini pada semester ini. Muat ulang halaman.",
        ));
    }
    homeroom_records::upsert_many_tx(&state.pool, &students).await?;
    Ok(SaveHomeroomDataResponse {
        saved: i64::try_from(students.len()).unwrap_or(i64::MAX),
    })
}

pub(crate) async fn lock_classroom(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    classroom_id: Uuid,
    semester_id: Option<Uuid>,
) -> Result<ClassroomLockResultDto, AppError> {
    let semester = resolve_homeroom_semester(state.academic.as_ref(), semester_id).await?;
    ensure_homeroom_access(
        state,
        user,
        classroom_id,
        semester.id,
        HomeroomScope::Manage,
    )
    .await?;
    let result = publish_bulk::publish_class(state, user, classroom_id, semester.id).await?;
    if result.published == 0 && result.already_published == 0 {
        return Err(AppError::bad_request(
            "Belum ada nilai yang terkirim untuk dikunci",
        ));
    }
    Ok(ClassroomLockResultDto {
        locked: true,
        published: result.published,
        already_published: result.already_published,
        without_scores: result.without_scores,
    })
}

pub(crate) async fn unlock_classroom(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    classroom_id: Uuid,
    semester_id: Option<Uuid>,
) -> Result<ClassroomUnlockResultDto, AppError> {
    let semester = resolve_homeroom_semester(state.academic.as_ref(), semester_id).await?;
    ensure_homeroom_access(
        state,
        user,
        classroom_id,
        semester.id,
        HomeroomScope::Manage,
    )
    .await?;
    let result = publish_bulk::unpublish_class(state, user, classroom_id, semester.id).await?;
    Ok(ClassroomUnlockResultDto {
        locked: false,
        unpublished: result.unpublished,
    })
}
