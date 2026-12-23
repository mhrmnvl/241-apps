use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::enrollments::domain::{
    ActiveEnrollmentSummaryDto, ClassroomCountDto, CountByClassroomsInput, CountBySemestersInput,
    DEFAULT_INTERNAL_LIMIT, EnrollmentCountDto, EnrollmentIdsInput, MAX_CLASSROOM_COUNT_IDS,
    MAX_ENROLLMENT_IDS, MAX_SEARCH_LIMIT, MAX_SEMESTER_COUNT_IDS, SearchEnrollmentsInput,
    SemesterCountDto,
};
use crate::modules::enrollments::repo::{internal, internal_counts, queries};
use crate::modules::enrollments::use_cases::enrich::{decorate_summaries, to_bare_summary};
use crate::state::StudentState;

pub(crate) async fn search(
    state: &StudentState,
    input: &SearchEnrollmentsInput,
) -> Result<Vec<ActiveEnrollmentSummaryDto>, AppError> {
    if input.student_id.is_none() && input.classroom_id.is_none() && input.semester_id.is_none() {
        return Err(AppError::bad_request(
            "Isi siswa, kelas, atau semester yang dicari",
        ));
    }
    let limit = input.limit.unwrap_or(DEFAULT_INTERNAL_LIMIT);
    if !(1..=MAX_SEARCH_LIMIT).contains(&limit) {
        return Err(AppError::bad_request(format!(
            "Jumlah data per halaman harus antara 1 dan {MAX_SEARCH_LIMIT}"
        )));
    }
    let rows = internal::search_rows(
        &state.pool,
        input.student_id,
        input.classroom_id,
        input.semester_id,
        limit,
    )
    .await?;
    decorate_summaries(state, rows, false).await
}

pub(crate) async fn count_by_classrooms(
    state: &StudentState,
    input: &CountByClassroomsInput,
) -> Result<Vec<ClassroomCountDto>, AppError> {
    if input.classroom_ids.len() > MAX_CLASSROOM_COUNT_IDS {
        return Err(AppError::bad_request(format!(
            "Maksimal {MAX_CLASSROOM_COUNT_IDS} kelas dalam satu permintaan"
        )));
    }
    internal_counts::count_active_by_classrooms(
        &state.pool,
        &input.classroom_ids,
        input.semester_id,
    )
    .await
}

pub(crate) async fn count_by_semesters(
    state: &StudentState,
    input: &CountBySemestersInput,
) -> Result<Vec<SemesterCountDto>, AppError> {
    if input.semester_ids.len() > MAX_SEMESTER_COUNT_IDS {
        return Err(AppError::bad_request(format!(
            "Maksimal {MAX_SEMESTER_COUNT_IDS} semester dalam satu permintaan"
        )));
    }
    internal_counts::count_by_semesters(&state.pool, &input.semester_ids).await
}

pub(crate) async fn find_active_bare(
    state: &StudentState,
    student_id: Uuid,
    semester_id: Option<Uuid>,
) -> Result<Option<ActiveEnrollmentSummaryDto>, AppError> {
    let row = internal::find_active_row(&state.pool, student_id, semester_id).await?;
    row.map(to_bare_summary).transpose()
}

pub(crate) async fn find_summary(
    state: &StudentState,
    id: Uuid,
) -> Result<Option<ActiveEnrollmentSummaryDto>, AppError> {
    let Some(row) = queries::find_by_id(&state.pool, id).await? else {
        return Ok(None);
    };
    let mut items = decorate_summaries(state, vec![row], false).await?;
    Ok(items.pop())
}

pub(crate) async fn list_by_classroom(
    state: &StudentState,
    classroom_id: Uuid,
    semester_id: Option<Uuid>,
    limit: Option<i64>,
    include_biodata: bool,
) -> Result<Vec<ActiveEnrollmentSummaryDto>, AppError> {
    let normalized_limit = limit
        .unwrap_or(DEFAULT_INTERNAL_LIMIT)
        .clamp(1, MAX_SEARCH_LIMIT);
    let rows = internal::list_active_by_classroom(
        &state.pool,
        classroom_id,
        semester_id,
        normalized_limit,
    )
    .await?;
    decorate_summaries(state, rows, include_biodata).await
}

pub(crate) async fn list_by_ids(
    state: &StudentState,
    input: &EnrollmentIdsInput,
) -> Result<Vec<ActiveEnrollmentSummaryDto>, AppError> {
    if input.ids.len() > MAX_ENROLLMENT_IDS {
        return Err(AppError::bad_request(format!(
            "Maksimal {MAX_ENROLLMENT_IDS} data dalam satu permintaan"
        )));
    }
    let rows = internal::find_many_active_by_ids(&state.pool, &input.ids).await?;
    decorate_summaries(state, rows, false).await
}

pub(crate) async fn count_active(
    state: &StudentState,
    input: &EnrollmentIdsInput,
) -> Result<EnrollmentCountDto, AppError> {
    if input.ids.len() > MAX_ENROLLMENT_IDS {
        return Err(AppError::bad_request(format!(
            "Maksimal {MAX_ENROLLMENT_IDS} data dalam satu permintaan"
        )));
    }
    let count = internal_counts::count_active_by_ids(&state.pool, &input.ids).await?;
    Ok(EnrollmentCountDto { count })
}

pub(crate) async fn count_by_classroom(
    state: &StudentState,
    classroom_id: Uuid,
) -> Result<EnrollmentCountDto, AppError> {
    let count = internal_counts::count_by_classroom(&state.pool, classroom_id).await?;
    Ok(EnrollmentCountDto { count })
}

pub(crate) async fn count_by_semester(
    state: &StudentState,
    semester_id: Uuid,
) -> Result<EnrollmentCountDto, AppError> {
    let count = internal_counts::count_by_semester(&state.pool, semester_id).await?;
    Ok(EnrollmentCountDto { count })
}
