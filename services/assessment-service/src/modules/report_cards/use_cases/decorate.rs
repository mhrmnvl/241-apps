use std::collections::{HashMap, HashSet};

use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::report_cards::dtos::ReportCardDto;
use crate::modules::report_cards::dtos_enrollment::{
    ReportCardEnrollmentClassroomDto, ReportCardEnrollmentDto, ReportCardEnrollmentProfileDto,
    ReportCardEnrollmentSemesterDto, ReportCardEnrollmentStudentDto, ReportCardEnrollmentUserDto,
    ReportCardNamedRefDto,
};
use crate::modules::report_cards::repo::queries::ReportCardRow;
use crate::platform::academic_lookup::{ClassroomDetail, SemesterContext};
use crate::platform::enrollment_lookup::EnrollmentSummary;
use crate::platform::profile_lookup::ProfileSummary;
use crate::state::AssessmentState;

fn unique_ids<I: IntoIterator<Item = Uuid>>(iter: I) -> Vec<Uuid> {
    let mut seen = HashSet::new();
    iter.into_iter().filter(|id| seen.insert(*id)).collect()
}

fn build_enrollment_dto(
    enr: &EnrollmentSummary,
    profiles: &HashMap<Uuid, ProfileSummary>,
    classrooms: &HashMap<Uuid, ClassroomDetail>,
    semesters: &HashMap<Uuid, SemesterContext>,
) -> ReportCardEnrollmentDto {
    let gender = enr
        .student_user_id
        .and_then(|uid| profiles.get(&uid))
        .map(|p| p.gender.clone())
        .filter(|g| !g.is_empty());
    let classroom = classrooms
        .get(&enr.classroom_id)
        .map(|c| ReportCardEnrollmentClassroomDto {
            name: c.name.clone(),
            code: Some(c.code.clone()),
            grade_name: c.grade_name.clone(),
        });
    let semester = semesters
        .get(&enr.semester_id)
        .map(|s| ReportCardEnrollmentSemesterDto {
            semester_type: Some(ReportCardNamedRefDto {
                name: s.type_name.clone(),
            }),
            academic_year: Some(ReportCardNamedRefDto {
                name: s.academic_year_name.clone(),
            }),
        });
    ReportCardEnrollmentDto {
        id: enr.id,
        classroom_id: enr.classroom_id,
        semester_id: enr.semester_id,
        student: Some(ReportCardEnrollmentStudentDto {
            nis: enr.student_nis.clone(),
            nisn: enr.student_nisn.clone(),
            user: Some(ReportCardEnrollmentUserDto {
                profile: Some(ReportCardEnrollmentProfileDto {
                    name: enr.student_name.clone(),
                    gender,
                }),
            }),
        }),
        classroom,
        semester,
    }
}

pub(super) async fn decorate_cards(
    state: &AssessmentState,
    rows: Vec<ReportCardRow>,
) -> Result<Vec<ReportCardDto>, AppError> {
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let enr_ids = unique_ids(rows.iter().map(|r| r.enrollment_id));
    let enrollments = state.enrollments.list_by_ids(&enr_ids).await?;
    let user_ids = unique_ids(enrollments.iter().filter_map(|e| e.student_user_id));
    let cls_ids = unique_ids(enrollments.iter().map(|e| e.classroom_id));
    let sem_ids = unique_ids(enrollments.iter().map(|e| e.semester_id));
    let (profiles, classroom_list, semester_list) = tokio::try_join!(
        state.profiles.find_by_user_ids(&user_ids),
        state.academic.list_classrooms(&cls_ids),
        state.academic.list_semesters(&sem_ids),
    )?;
    let enr_map: HashMap<Uuid, EnrollmentSummary> =
        enrollments.into_iter().map(|e| (e.id, e)).collect();
    let cls_map: HashMap<Uuid, ClassroomDetail> =
        classroom_list.into_iter().map(|c| (c.id, c)).collect();
    let sem_map: HashMap<Uuid, SemesterContext> =
        semester_list.into_iter().map(|s| (s.id, s)).collect();
    Ok(rows
        .into_iter()
        .map(|row| {
            let enrollment = enr_map
                .get(&row.enrollment_id)
                .map(|enr| build_enrollment_dto(enr, &profiles, &cls_map, &sem_map));
            ReportCardDto {
                id: row.id,
                enrollment_id: row.enrollment_id,
                total_average: row.total_average,
                rank: row.rank,
                employee_note: row.employee_note,
                is_published: row.is_published,
                created_at: row.created_at,
                updated_at: row.updated_at,
                subjects: row.subjects,
                enrollment,
            }
        })
        .collect())
}

pub(super) async fn decorate_one(
    state: &AssessmentState,
    row: ReportCardRow,
) -> Result<ReportCardDto, AppError> {
    decorate_cards(state, vec![row])
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| AppError::internal("failed to decorate report card"))
}
