use std::collections::{HashMap, HashSet};

use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::promotions::domain::{
    PromotionInput, PromotionResultDto, validate_student_decision,
};
use crate::modules::promotions::repo;
use crate::modules::promotions::use_cases::semester_resolver;
use crate::platform::academic_types::ClassroomDetail;
use crate::state::StudentState;

pub(crate) async fn execute(
    state: &StudentState,
    input: &PromotionInput,
) -> Result<PromotionResultDto, AppError> {
    if input.students.is_empty() {
        return Err(AppError::bad_request(
            "Daftar siswa untuk kenaikan kelas tidak boleh kosong",
        ));
    }

    let semesters = semester_resolver::resolve_both(
        state,
        input.source_academic_year_id,
        input.target_academic_year_id,
    )
    .await?;

    let classroom_ids = collect_classroom_ids(input);
    let classrooms = state
        .academic_lookup
        .list_classrooms_by_ids(&classroom_ids)
        .await?;
    let classroom_by_id: HashMap<Uuid, ClassroomDetail> = classrooms
        .into_iter()
        .map(|classroom| (classroom.id, classroom))
        .collect();

    validate_all_decisions(
        input,
        &classroom_by_id,
        semesters.source.academic_year_id,
        semesters.target.academic_year_id,
    )?;

    let grade_id_by_classroom: HashMap<Uuid, Uuid> = classroom_by_id
        .iter()
        .map(|(&id, classroom)| (id, classroom.grade_id))
        .collect();

    let result = repo::execute_promotion(
        &state.pool,
        semesters.source.id,
        semesters.target.id,
        &input.students,
        &grade_id_by_classroom,
    )
    .await?;

    tracing::info!(
        promoted = result.promoted,
        repeated = result.repeated,
        skipped = result.skipped,
        "student promotion completed"
    );

    Ok(result)
}

fn validate_all_decisions(
    input: &PromotionInput,
    classroom_by_id: &HashMap<Uuid, ClassroomDetail>,
    source_academic_year_id: Uuid,
    target_academic_year_id: Uuid,
) -> Result<(), AppError> {
    for student in &input.students {
        let source = classroom_by_id
            .get(&student.source_classroom_id)
            .ok_or_else(|| {
                AppError::not_found(format!(
                    "Source classroom with ID {} not found",
                    student.source_classroom_id
                ))
            })?;
        let target = classroom_by_id
            .get(&student.target_classroom_id)
            .ok_or_else(|| {
                AppError::not_found(format!(
                    "Target classroom with ID {} not found",
                    student.target_classroom_id
                ))
            })?;
        validate_student_decision(
            student,
            source,
            target,
            source_academic_year_id,
            target_academic_year_id,
        )?;
    }
    Ok(())
}

fn collect_classroom_ids(input: &PromotionInput) -> Vec<Uuid> {
    let mut seen = HashSet::with_capacity(input.students.len() * 2);
    let mut ids = Vec::new();
    for student in &input.students {
        if seen.insert(student.source_classroom_id) {
            ids.push(student.source_classroom_id);
        }
        if seen.insert(student.target_classroom_id) {
            ids.push(student.target_classroom_id);
        }
    }
    ids
}
