use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use crate::modules::exam_rooms::dtos::{
    IssueSemesterNumbersRequest, IssueSemesterNumbersResponseDto, LookupParticipantNumbersRequest,
    LookupParticipantNumbersResponseDto, ParticipantNumberItemDto,
};
use crate::state::ExamState;

use super::audit_mirror;

const MAX_LOOKUP_STUDENTS: usize = 1_000;

pub(crate) async fn issue_semester_participant_numbers(
    state: &ExamState,
    actor_id: Uuid,
    req: IssueSemesterNumbersRequest,
) -> Result<IssueSemesterNumbersResponseDto, AppError> {
    let result = state
        .student
        .issue_participant_numbers(req.semester_id)
        .await?;
    audit_mirror(
        state,
        actor_id,
        "exam.participant_numbers.issue",
        "semester",
        req.semester_id,
        json!({
            "semesterId": req.semester_id,
            "issued": result.issued,
            "skippedCount": result.skipped.len(),
        }),
    )
    .await;
    Ok(IssueSemesterNumbersResponseDto {
        issued: result.issued,
        skipped: result.skipped,
    })
}

pub(crate) async fn lookup_participant_numbers(
    state: &ExamState,
    req: LookupParticipantNumbersRequest,
) -> Result<LookupParticipantNumbersResponseDto, AppError> {
    if req.student_ids.len() > MAX_LOOKUP_STUDENTS {
        return Err(AppError::bad_request("TOO_MANY_STUDENTS").with("max", MAX_LOOKUP_STUDENTS));
    }
    let numbers = state
        .student
        .lookup_participant_numbers(&req.student_ids, req.semester_id)
        .await?;
    let mut items: Vec<ParticipantNumberItemDto> = numbers
        .into_iter()
        .map(|(student_id, number)| ParticipantNumberItemDto { student_id, number })
        .collect();
    items.sort_by_key(|item| item.student_id);
    Ok(LookupParticipantNumbersResponseDto { items })
}
