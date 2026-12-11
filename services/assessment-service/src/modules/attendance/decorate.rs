use std::collections::{HashMap, HashSet};

use platform_core::error::AppError;
use uuid::Uuid;

use super::dtos::{
    AttendanceClassroomRefDto, AttendanceDto, AttendanceEnrollmentDto, AttendanceScheduleDto,
    AttendanceStudentRefDto, AttendanceSubjectRefDto, AttendanceTeachingAssignmentDto,
    AttendanceUserDto, AttendanceUserProfileDto,
};
use super::repo::AttendanceRow;
use crate::platform::academic_lookup::{ScheduleRef, TeachingAssignmentDetail};
use crate::platform::enrollment_lookup::EnrollmentSummary;
use crate::shared::types::AttendanceStatus;
use crate::state::AssessmentState;

fn dedup_ids(iter: impl IntoIterator<Item = Uuid>) -> Vec<Uuid> {
    let mut seen = HashSet::new();
    iter.into_iter().filter(|id| seen.insert(*id)).collect()
}

pub(crate) fn to_plain_dto(row: AttendanceRow) -> Result<AttendanceDto, AppError> {
    Ok(AttendanceDto {
        schedule: None,
        enrollment: None,
        id: row.id,
        enrollment_id: row.enrollment_id,
        schedule_id: row.schedule_id,
        date: row.date.to_jiff(),
        status: AttendanceStatus::from_db(&row.status)?,
        note: row.note,
    })
}

fn to_enrollment_ref(enrollment: &EnrollmentSummary) -> AttendanceEnrollmentDto {
    let user_id = enrollment
        .student_user_id
        .map(|uid| uid.to_string())
        .unwrap_or_default();
    let user = enrollment.student_user_id.map(|uid| AttendanceUserDto {
        id: uid,
        identifier: enrollment.student_nis.clone().unwrap_or_default(),
        is_active: true,
        profile: Some(AttendanceUserProfileDto {
            name: enrollment.student_name.clone().unwrap_or_default(),
        }),
    });
    AttendanceEnrollmentDto {
        id: enrollment.id,
        student_id: enrollment.student_id,
        classroom_id: enrollment.classroom_id,
        semester_id: enrollment.semester_id,
        student: Some(AttendanceStudentRefDto {
            id: enrollment.student_id,
            user_id,
            user,
        }),
    }
}

fn to_schedule_ref(
    schedule: ScheduleRef,
    assignments: &HashMap<Uuid, &TeachingAssignmentDetail>,
) -> AttendanceScheduleDto {
    let teaching_assignment = assignments
        .get(&schedule.teaching_assignment_id)
        .copied()
        .map(|ta| AttendanceTeachingAssignmentDto {
            id: ta.id,
            subject: Some(AttendanceSubjectRefDto {
                id: ta.subject_id,
                code: ta.subject_code.clone(),
                name: ta.subject_name.clone(),
            }),
            classroom: Some(AttendanceClassroomRefDto {
                id: ta.classroom_id,
                code: ta.classroom_code.clone(),
                name: ta.classroom_name.clone(),
            }),
        });
    AttendanceScheduleDto {
        id: schedule.id,
        teaching_assignment_id: schedule.teaching_assignment_id,
        time_slot_id: schedule.time_slot_id,
        teaching_assignment,
    }
}

pub(crate) async fn decorate_attendances(
    state: &AssessmentState,
    rows: Vec<AttendanceRow>,
) -> Result<Vec<AttendanceDto>, AppError> {
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let enr_ids = dedup_ids(rows.iter().map(|r| r.enrollment_id));
    let sched_ids = dedup_ids(rows.iter().filter_map(|r| r.schedule_id));
    let (enrollments, schedules) = tokio::try_join!(
        state.enrollments.list_by_ids(&enr_ids),
        state.academic.list_schedules(&sched_ids),
    )?;
    let ta_ids = dedup_ids(schedules.iter().map(|s| s.teaching_assignment_id));
    let assignments = state.academic.list_teaching_assignments(&ta_ids).await?;

    let enr_map: HashMap<Uuid, &EnrollmentSummary> =
        enrollments.iter().map(|e| (e.id, e)).collect();
    let sched_map: HashMap<Uuid, ScheduleRef> = schedules.iter().map(|s| (s.id, *s)).collect();
    let ta_map: HashMap<Uuid, &TeachingAssignmentDetail> =
        assignments.iter().map(|a| (a.id, a)).collect();

    rows.into_iter()
        .map(|row| {
            let schedule = row
                .schedule_id
                .and_then(|sid| sched_map.get(&sid).copied())
                .map(|sched| to_schedule_ref(sched, &ta_map));
            let enrollment = enr_map
                .get(&row.enrollment_id)
                .copied()
                .map(to_enrollment_ref);
            let mut dto = to_plain_dto(row)?;
            dto.schedule = schedule;
            dto.enrollment = enrollment;
            Ok(dto)
        })
        .collect()
}
