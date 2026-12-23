use platform_core::error::AppError;

use crate::modules::enrollments::domain::{
    BulkCreateEnrollmentInput, BulkCreateResultDto, Placement,
};
use crate::modules::enrollments::use_cases::place::{load_seats, place_in_tx};
use crate::state::StudentState;

pub(crate) async fn execute(
    state: &StudentState,
    input: BulkCreateEnrollmentInput,
) -> Result<BulkCreateResultDto, AppError> {
    if input.enrollments.is_empty() {
        return Err(AppError::bad_request(
            "At least one enrollment item is required",
        ));
    }
    let rows: Vec<Placement> = input
        .enrollments
        .into_iter()
        .map(|item| Placement {
            student_id: item.student_id,
            classroom_id: item.classroom_id,
            semester_id: item.semester_id,
        })
        .collect();
    let seats = load_seats(state, rows.iter().map(|row| row.classroom_id)).await?;

    let mut tx = state.pool.begin().await?;
    let outcome = place_in_tx(&mut tx, &rows, Some(&seats)).await?;
    tx.commit().await?;

    let errors = outcome
        .already_enrolled
        .iter()
        .map(|student_id| format!("Student {student_id} is already enrolled in this semester"))
        .collect();
    Ok(BulkCreateResultDto {
        created: outcome.placed.len(),
        skipped: outcome.already_enrolled.len(),
        errors,
    })
}
