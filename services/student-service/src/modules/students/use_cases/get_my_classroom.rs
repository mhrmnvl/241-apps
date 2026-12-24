use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::enrollments;
use crate::modules::students::domain::MyClassroomDto;
use crate::modules::students::repo::identity_read;
use crate::state::StudentState;

const CLASSMATE_LIMIT: i64 = 40;
const SUBJECT_LIMIT: u32 = 60;

pub(crate) async fn execute(
    state: &StudentState,
    user_id: Uuid,
) -> Result<Option<MyClassroomDto>, AppError> {
    let Some(student_id) = identity_read::find_student_id_by_user(&state.pool, user_id).await?
    else {
        return Ok(None);
    };
    let Some((classroom_id, semester_id)) =
        enrollments::find_active_semester_for_student(&state.pool, student_id).await?
    else {
        return Ok(None);
    };

    let (context, semester, classmates) = tokio::try_join!(
        state.academic_lookup.find_classroom_context(
            classroom_id,
            Some(semester_id),
            Some(SUBJECT_LIMIT),
        ),
        state.academic_lookup.find_semester_context(semester_id),
        enrollments::list_classmates_for_classroom(
            state,
            classroom_id,
            semester_id,
            CLASSMATE_LIMIT,
        ),
    )?;

    let Some(context) = context else {
        return Ok(None);
    };
    Ok(Some(MyClassroomDto {
        classroom: context.classroom,
        semester: semester.map(Into::into),
        structure: context.structure,
        supervisor: context.supervisor,
        classmates,
        subjects: context.subjects,
    }))
}
