use std::collections::HashMap;

use service_kit::auth::AuthenticatedUser;
use service_kit::error::AppError;
use uuid::Uuid;

use crate::clients::enrollment_lookup::EnrollmentSummary;
use crate::modules::homeroom::access::{HomeroomScope, ensure_homeroom_access};
use crate::modules::homeroom::domain::HOMEROOM_ENROLLMENT_LIMIT;
use crate::modules::homeroom::dto::{HomeroomDataDto, HomeroomStudentDto};
use crate::modules::homeroom::repo::homeroom_records::StoredHomeroomRecord;
use crate::modules::homeroom::repo::{homeroom_extras, homeroom_records};
use crate::shared::attendance_days::absence_days;
use crate::shared::classroom_lock::is_classroom_locked;
use crate::shared::signers::resolve_homeroom_semester;
use crate::state::AssessmentState;

use super::homeroom_students::{assemble_students, group_achievements};

fn collect_prefill_ids(
    enrollments: &[EnrollmentSummary],
    saved: &HashMap<Uuid, StoredHomeroomRecord>,
) -> Vec<Uuid> {
    enrollments
        .iter()
        .filter(|enr| {
            saved.get(&enr.id).is_none_or(|r| {
                r.sick_days.is_none() || r.excused_days.is_none() || r.absent_days.is_none()
            })
        })
        .map(|enr| enr.id)
        .collect()
}

async fn load_homeroom_students(
    state: &AssessmentState,
    classroom_id: Uuid,
    semester_id: Uuid,
    enrollments: &[EnrollmentSummary],
) -> Result<(Vec<HomeroomStudentDto>, i64, bool), AppError> {
    let enrollment_ids: Vec<Uuid> = enrollments.iter().map(|e| e.id).collect();
    let user_ids: Vec<Uuid> = enrollments
        .iter()
        .filter_map(|e| e.student_user_id)
        .collect();
    let student_ids: Vec<Uuid> = enrollments.iter().map(|e| e.student_id).collect();
    let (
        mut saved,
        raw_achievements,
        (activity_count, mut cocurriculars),
        profiles,
        personal_data,
        is_locked,
    ) = tokio::try_join!(
        homeroom_records::find_by_enrollments(&state.pool, &enrollment_ids),
        state
            .academic
            .list_achievements(semester_id, &enrollment_ids),
        homeroom_extras::load_cocurriculars_for_class(
            &state.pool,
            classroom_id,
            semester_id,
            &enrollment_ids,
        ),
        state.profiles.find_by_user_ids(&user_ids),
        state.students.find_personal_data(&student_ids),
        is_classroom_locked(state, &enrollment_ids),
    )?;
    let prefill_ids = collect_prefill_ids(enrollments, &saved);
    let attendance_map = absence_days(&state.pool, &prefill_ids).await?;
    let mut achievements = group_achievements(raw_achievements);
    let mut contacts: HashMap<_, _> = personal_data
        .into_iter()
        .map(|student| (student.id, student.parent_contacts))
        .collect();
    let students = assemble_students(
        enrollments,
        &profiles,
        &mut contacts,
        &mut saved,
        &attendance_map,
        &mut achievements,
        &mut cocurriculars,
    );
    Ok((students, activity_count, is_locked))
}

pub(crate) async fn get_homeroom_data(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    classroom_id: Uuid,
    semester_id: Option<Uuid>,
) -> Result<HomeroomDataDto, AppError> {
    let semester = resolve_homeroom_semester(state.academic.as_ref(), semester_id).await?;
    ensure_homeroom_access(state, user, classroom_id, semester.id, HomeroomScope::Read).await?;
    let enrollments = state
        .enrollments
        .list_by_classroom(
            classroom_id,
            Some(semester.id),
            Some(HOMEROOM_ENROLLMENT_LIMIT),
        )
        .await?;
    let (students, activity_count, is_locked) =
        load_homeroom_students(state, classroom_id, semester.id, &enrollments).await?;
    Ok(HomeroomDataDto {
        classroom_id,
        semester_id: semester.id,
        is_even_semester: semester.is_even,
        is_locked,
        cocurricular_activity_count: activity_count,
        students,
    })
}
