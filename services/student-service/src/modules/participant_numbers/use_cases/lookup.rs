use platform_core::error::AppError;
use sqlx::PgPool;

use crate::modules::participant_numbers::domain::{
    LookupParticipantNumbersInput, ParticipantNumberEntryDto,
};
use crate::modules::participant_numbers::repo;

pub(crate) async fn execute(
    pool: &PgPool,
    input: &LookupParticipantNumbersInput,
) -> Result<Vec<ParticipantNumberEntryDto>, AppError> {
    input.validate()?;
    if input.student_ids.is_empty() {
        return Ok(Vec::new());
    }
    repo::find_by_students(pool, input.semester_id, &input.student_ids).await
}
