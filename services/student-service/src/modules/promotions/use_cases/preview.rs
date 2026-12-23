use platform_core::error::AppError;

use crate::modules::enrollments::place::load_seats;
use crate::modules::promotions::domain::{PromotionInput, PromotionPreviewDto, compute_preview};
use crate::modules::promotions::repo::{self, PromotionMoves};
use crate::modules::promotions::use_cases::semester_resolver;
use crate::state::StudentState;

pub(crate) async fn execute(
    state: &StudentState,
    input: &PromotionInput,
) -> Result<PromotionPreviewDto, AppError> {
    let preview = compute_preview(input)?;
    let semesters = semester_resolver::resolve_both(
        state,
        input.source_academic_year_id,
        input.target_academic_year_id,
    )
    .await?;
    let target_ids = input.students.iter().map(|row| row.target_classroom_id);
    let seats = load_seats(state, target_ids).await?;
    let moves = PromotionMoves {
        source_semester_id: semesters.source.id,
        target_semester_id: semesters.target.id,
        students: &input.students,
    };
    let full = repo::preview_full_classes(&state.pool, &moves, &seats).await?;
    Ok(PromotionPreviewDto {
        full_classes: full.into_iter().map(Into::into).collect(),
        ..preview
    })
}
