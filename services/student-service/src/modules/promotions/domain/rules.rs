use platform_core::error::AppError;
use uuid::Uuid;

use super::{
    PromotableEnrollment, PromotionAction, PromotionInput, PromotionPreviewDto,
    PromotionPreviewItemDto, PromotionRecommendationDto, PromotionRecommendationItemDto,
    PromotionStudentInput, TargetClassroom, is_same_section,
};
use crate::platform::academic_types::ClassroomDetail;

pub fn assert_different_years(
    source_academic_year_id: Uuid,
    target_academic_year_id: Uuid,
) -> Result<(), AppError> {
    if source_academic_year_id == target_academic_year_id {
        return Err(AppError::bad_request(
            "Promotion moves students between academic years. To move between the terms of one year, use rollover.",
        ));
    }
    Ok(())
}

pub fn build_recommendations(
    mut enrollments: Vec<PromotableEnrollment>,
    target_classrooms: &[TargetClassroom],
) -> PromotionRecommendationDto {
    enrollments.sort_by(|a, b| {
        a.source_grade_level
            .cmp(&b.source_grade_level)
            .then_with(|| a.source_classroom_code.cmp(&b.source_classroom_code))
            .then_with(|| a.student_name.cmp(&b.student_name))
            .then_with(|| a.student_id.cmp(&b.student_id))
    });

    let mut sorted_levels: Vec<i32> = enrollments
        .iter()
        .map(|enrollment| enrollment.source_grade_level)
        .chain(target_classrooms.iter().map(|c| c.grade_level))
        .collect();
    sorted_levels.sort_unstable();
    sorted_levels.dedup();
    let max_level = sorted_levels.last().copied();

    let mut excluded_graduating_count = 0usize;
    let mut items = Vec::new();

    for enrollment in enrollments {
        if max_level.is_some_and(|max| enrollment.source_grade_level >= max) {
            excluded_graduating_count += 1;
            continue;
        }
        let target = find_target_classroom(&enrollment, &sorted_levels, target_classrooms);
        items.push(PromotionRecommendationItemDto {
            student_id: enrollment.student_id,
            student_name: enrollment.student_name,
            nis: enrollment.nis,
            source_classroom_id: enrollment.source_classroom_id,
            source_classroom_name: enrollment.source_classroom_code,
            source_level: enrollment.source_grade_name,
            recommended_action: PromotionAction::Promote,
            target_classroom_id: target.map(|c| c.id),
            target_classroom_name: target.map(|c| c.code.clone()),
            target_level: target.map(|c| c.grade_name.clone()),
            average_score: enrollment.average_score,
        });
    }

    let total_students = items.len();
    PromotionRecommendationDto {
        items,
        total_students,
        excluded_graduating_count,
    }
}

fn find_target_classroom<'a>(
    enrollment: &PromotableEnrollment,
    sorted_levels: &[i32],
    target_classrooms: &'a [TargetClassroom],
) -> Option<&'a TargetClassroom> {
    let idx = sorted_levels
        .iter()
        .position(|&lvl| lvl == enrollment.source_grade_level)?;
    let next_level = *sorted_levels.get(idx + 1)?;

    let matching: Vec<&TargetClassroom> = target_classrooms
        .iter()
        .filter(|classroom| classroom.grade_level == next_level)
        .collect();

    matching
        .iter()
        .copied()
        .find(|classroom| is_same_section(&enrollment.source_classroom_code, &classroom.code))
        .or_else(|| {
            matching
                .iter()
                .copied()
                .find(|classroom| classroom.code == enrollment.source_classroom_code)
        })
        .or_else(|| matching.first().copied())
}

pub fn compute_preview(input: &PromotionInput) -> Result<PromotionPreviewDto, AppError> {
    assert_different_years(input.source_academic_year_id, input.target_academic_year_id)?;
    if input.students.is_empty() {
        return Err(AppError::bad_request(
            "Daftar siswa untuk kenaikan kelas tidak boleh kosong",
        ));
    }

    let mut promoted_count = 0usize;
    let mut repeated_count = 0usize;
    for student in &input.students {
        match student.action {
            PromotionAction::Promote => promoted_count += 1,
            PromotionAction::Repeat => repeated_count += 1,
        }
    }

    let mut items = Vec::with_capacity(2);
    if promoted_count > 0 {
        items.push(PromotionPreviewItemDto {
            action: PromotionAction::Promote,
            student_count: promoted_count,
        });
    }
    if repeated_count > 0 {
        items.push(PromotionPreviewItemDto {
            action: PromotionAction::Repeat,
            student_count: repeated_count,
        });
    }

    Ok(PromotionPreviewDto {
        items,
        total_students: input.students.len(),
        promoted_count,
        repeated_count,
        full_classes: Vec::new(),
    })
}

pub fn validate_student_decision(
    student: &PromotionStudentInput,
    source_classroom: &ClassroomDetail,
    target_classroom: &ClassroomDetail,
    source_academic_year_id: Uuid,
    target_academic_year_id: Uuid,
) -> Result<(), AppError> {
    if source_classroom.academic_year_id != source_academic_year_id {
        return Err(AppError::bad_request(format!(
            "Source classroom \"{}\" does not belong to source academic year",
            source_classroom.code
        )));
    }
    if target_classroom.academic_year_id != target_academic_year_id {
        return Err(AppError::bad_request(format!(
            "Target classroom \"{}\" does not belong to target academic year",
            target_classroom.code
        )));
    }

    let source_level = require_grade_level(source_classroom, "Source")?;
    let target_level = require_grade_level(target_classroom, "Target")?;

    match student.action {
        PromotionAction::Promote => {
            if target_level <= source_level {
                return Err(AppError::bad_request(format!(
                    "PROMOTE expects target level higher than {source_level}, but got {target_level}"
                )));
            }
        }
        PromotionAction::Repeat => {
            let has_reason = student
                .decline_reason
                .as_deref()
                .map(str::trim)
                .is_some_and(|reason| !reason.is_empty());
            if !has_reason {
                return Err(AppError::bad_request(
                    "REPEAT action requires a declineReason",
                ));
            }
            if target_level != source_level {
                return Err(AppError::bad_request(format!(
                    "REPEAT expects target level {source_level}, but got {target_level}"
                )));
            }
        }
    }

    Ok(())
}

fn require_grade_level(classroom: &ClassroomDetail, role: &str) -> Result<i32, AppError> {
    classroom.grade_level.ok_or_else(|| {
        AppError::bad_request(format!(
            "{role} classroom \"{}\" has no grade level",
            classroom.code
        ))
    })
}
