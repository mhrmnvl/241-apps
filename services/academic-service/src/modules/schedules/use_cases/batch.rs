use service_kit::error::AppError;
use service_kit::time::today_jakarta;
use uuid::Uuid;

use super::resolve_teacher_conflict_error;
use crate::modules::schedules::domain::schedule_dto::{
    BatchScheduleResultDto, classroom_conflict_error,
};
use crate::modules::schedules::domain::schedule_inputs::BatchUpsertScheduleInput;
use crate::modules::schedules::repo::batch_repo::{self, BatchOutcome};
use crate::state::AcademicState;

pub(crate) async fn batch_upsert(
    state: &AcademicState,
    classroom_id: Uuid,
    input: BatchUpsertScheduleInput,
) -> Result<BatchScheduleResultDto, AppError> {
    let validated = input.validate()?;
    match batch_repo::upsert_day_tx(
        &state.pool,
        classroom_id,
        &validated,
        today_jakarta(&state.tz),
    )
    .await?
    {
        BatchOutcome::Committed(created) => Ok(BatchScheduleResultDto {
            created,
            day: validated.day,
        }),
        BatchOutcome::ClassroomConflict(clash) => Err(classroom_conflict_error(&clash)),
        BatchOutcome::TeacherConflict(clash) => {
            Err(resolve_teacher_conflict_error(state, &clash).await)
        }
    }
}
