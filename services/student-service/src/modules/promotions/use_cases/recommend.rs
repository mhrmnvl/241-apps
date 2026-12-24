use std::collections::{HashMap, HashSet};

use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::promotions::domain::{
    GenerateRecommendationInput, PromotableEnrollment, PromotionRecommendationDto, TargetClassroom,
    build_recommendations,
};
use crate::modules::promotions::repo::{self, ActivePromotionEnrollmentRow};
use crate::modules::promotions::use_cases::semester_resolver;
use crate::platform::academic_lookup::ClassroomDetail;
use crate::platform::profile_lookup::ProfileSummary;
use crate::platform::report_card_lookup::ReportCardAverage;
use crate::state::StudentState;

pub(crate) async fn execute(
    state: &StudentState,
    input: &GenerateRecommendationInput,
) -> Result<PromotionRecommendationDto, AppError> {
    let source_semester = semester_resolver::resolve_source(
        state,
        input.source_academic_year_id,
        input.target_academic_year_id,
    )
    .await?;

    let rows = repo::list_active_enrollments_for_semester(&state.pool, source_semester.id).await?;
    if rows.is_empty() {
        return Ok(PromotionRecommendationDto {
            items: Vec::new(),
            total_students: 0,
            excluded_graduating_count: 0,
        });
    }

    let user_ids = unique_user_ids(&rows);
    let enrollment_ids: Vec<Uuid> = rows.iter().map(|row| row.id).collect();

    let (profiles, source_classrooms, target_classrooms, averages) = tokio::try_join!(
        state.profile_lookup.find_by_user_ids(&user_ids),
        state
            .academic_lookup
            .list_classrooms_by_academic_year(source_semester.academic_year_id),
        state
            .academic_lookup
            .list_classrooms_by_academic_year(input.target_academic_year_id),
        state
            .report_card_lookup
            .find_averages_by_enrollment_ids(&enrollment_ids),
    )?;

    let promotables = assemble_promotables(rows, &profiles, source_classrooms, averages);
    let targets: Vec<TargetClassroom> = target_classrooms
        .into_iter()
        .filter_map(|classroom| {
            Some(TargetClassroom {
                id: classroom.id,
                code: classroom.code,
                grade_level: classroom.grade_level?,
                grade_name: classroom.grade_name.unwrap_or_default(),
            })
        })
        .collect();

    Ok(build_recommendations(promotables, &targets))
}

fn unique_user_ids(rows: &[ActivePromotionEnrollmentRow]) -> Vec<Uuid> {
    let mut seen = HashSet::with_capacity(rows.len());
    rows.iter()
        .map(|row| row.student_user_id)
        .filter(|id| seen.insert(*id))
        .collect()
}

fn assemble_promotables(
    rows: Vec<ActivePromotionEnrollmentRow>,
    profiles: &HashMap<Uuid, ProfileSummary>,
    source_classrooms: Vec<ClassroomDetail>,
    averages: Vec<ReportCardAverage>,
) -> Vec<PromotableEnrollment> {
    let source_by_id: HashMap<Uuid, ClassroomDetail> = source_classrooms
        .into_iter()
        .map(|classroom| (classroom.id, classroom))
        .collect();
    let average_by_enrollment: HashMap<Uuid, Option<f64>> = averages
        .into_iter()
        .map(|item| (item.enrollment_id, item.total_average))
        .collect();

    rows.into_iter()
        .filter_map(|row| {
            let classroom = source_by_id.get(&row.classroom_id)?;
            let source_grade_level = classroom.grade_level?;
            let student_name = profiles
                .get(&row.student_user_id)
                .map_or_else(|| "-".to_owned(), |profile| profile.name.clone());
            Some(PromotableEnrollment {
                student_id: row.student_id,
                student_name,
                nis: row.student_nis,
                source_classroom_id: classroom.id,
                source_classroom_code: classroom.code.clone(),
                source_grade_level,
                source_grade_name: classroom.grade_name.clone().unwrap_or_default(),
                average_score: average_by_enrollment.get(&row.id).copied().flatten(),
            })
        })
        .collect()
}
