use std::collections::HashMap;

use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::homeroom::access::{HomeroomScope, ensure_homeroom_access};
use crate::modules::homeroom::domain::{
    HOMEROOM_ENROLLMENT_LIMIT, cmp_name, format_achievement_note,
};
use crate::modules::homeroom::dtos::{
    AbsenceTotalsDto, HomeroomAchievementDto, HomeroomCocurricularDto, HomeroomDataDto,
    HomeroomStudentDto,
};
use crate::modules::homeroom::repo::homeroom_records::StoredHomeroomRecord;
use crate::modules::homeroom::repo::{homeroom_extras, homeroom_records};
use crate::platform::academic_lookup::StudentAchievement;
use crate::platform::enrollment_lookup::EnrollmentSummary;
use crate::platform::profile_lookup::ProfileSummary;
use crate::shared::classroom_lock::is_classroom_locked;
use crate::shared::signers::resolve_homeroom_semester;
use crate::state::AssessmentState;

fn group_achievements(rows: Vec<StudentAchievement>) -> HashMap<Uuid, Vec<HomeroomAchievementDto>> {
    let mut grouped: HashMap<Uuid, Vec<HomeroomAchievementDto>> = HashMap::new();
    for row in rows {
        let note = format_achievement_note(
            row.rank.as_deref(),
            row.level_name.as_deref(),
            row.field_name.as_deref(),
        );
        grouped
            .entry(row.enrollment_id)
            .or_default()
            .push(HomeroomAchievementDto {
                name: row.name,
                note,
                level: row.level_name,
                rank: row.rank,
                field: row.field_name,
            });
    }
    grouped
}

fn non_empty_opt(raw: &str) -> Option<String> {
    (!raw.is_empty()).then(|| raw.to_owned())
}

fn build_student_dto(
    enrollment: &EnrollmentSummary,
    profile: Option<&ProfileSummary>,
    saved: Option<StoredHomeroomRecord>,
    prefill: AbsenceTotalsDto,
    achievements: Vec<HomeroomAchievementDto>,
    cocurriculars: Vec<HomeroomCocurricularDto>,
) -> HomeroomStudentDto {
    let pick_days = |get: fn(&StoredHomeroomRecord) -> Option<i32>, fallback: i32| {
        saved.as_ref().and_then(get).unwrap_or(fallback)
    };
    let sick_days = pick_days(|r| r.sick_days, prefill.sick_days);
    let excused_days = pick_days(|r| r.excused_days, prefill.excused_days);
    let absent_days = pick_days(|r| r.absent_days, prefill.absent_days);
    HomeroomStudentDto {
        enrollment_id: enrollment.id,
        student_name: enrollment.student_name.clone(),
        student_nis: enrollment.student_nis.clone(),
        student_nisn: enrollment.student_nisn.clone(),
        gender: profile.and_then(|p| non_empty_opt(&p.gender)),
        birth_place: profile.and_then(|p| non_empty_opt(&p.birth_place)),
        birth_date: profile.and_then(|p| non_empty_opt(&p.birth_date)),
        achievements,
        cocurriculars,
        extracurriculars: saved
            .as_ref()
            .map(|r| r.extracurriculars.clone())
            .unwrap_or_default(),
        worship_conduct: saved.as_ref().and_then(|r| r.worship_conduct),
        moral_conduct: saved.as_ref().and_then(|r| r.moral_conduct),
        diligence: saved.as_ref().and_then(|r| r.diligence),
        discipline: saved.as_ref().and_then(|r| r.discipline),
        neatness: saved.as_ref().and_then(|r| r.neatness),
        cleanliness: saved.as_ref().and_then(|r| r.cleanliness),
        sick_days,
        excused_days,
        absent_days,
        homeroom_note: saved.as_ref().and_then(|r| r.homeroom_note.clone()),
        cocurricular_note: saved.as_ref().and_then(|r| r.cocurricular_note.clone()),
        promotion_status: saved.as_ref().and_then(|r| r.promotion_status),
        promotion_target: saved.and_then(|r| r.promotion_target),
    }
}

fn collect_prefill_ids(
    enrollments: &[EnrollmentSummary],
    saved: &HashMap<Uuid, StoredHomeroomRecord>,
) -> Vec<Uuid> {
    enrollments
        .iter()
        .filter(|enr| {
            saved.get(&enr.id).is_none_or(|r| {
                r.sick_days.is_none() || r.excused_days.is_none() || r.absent_days.is_none()
            })
        })
        .map(|enr| enr.id)
        .collect()
}

fn assemble_students(
    enrollments: &[EnrollmentSummary],
    profiles: &HashMap<Uuid, ProfileSummary>,
    saved: &mut HashMap<Uuid, StoredHomeroomRecord>,
    attendance_map: &HashMap<Uuid, AbsenceTotalsDto>,
    achievements: &mut HashMap<Uuid, Vec<HomeroomAchievementDto>>,
    cocurriculars: &mut HashMap<Uuid, Vec<HomeroomCocurricularDto>>,
) -> Vec<HomeroomStudentDto> {
    let mut students: Vec<HomeroomStudentDto> = enrollments
        .iter()
        .map(|enr| {
            let profile = enr.student_user_id.and_then(|uid| profiles.get(&uid));
            let prefill = attendance_map.get(&enr.id).copied().unwrap_or_default();
            build_student_dto(
                enr,
                profile,
                saved.remove(&enr.id),
                prefill,
                achievements.remove(&enr.id).unwrap_or_default(),
                cocurriculars.remove(&enr.id).unwrap_or_default(),
            )
        })
        .collect();
    students.sort_by(|a, b| {
        cmp_name(a.student_name.as_deref(), b.student_name.as_deref())
            .then_with(|| a.enrollment_id.cmp(&b.enrollment_id))
    });
    students
}

async fn load_homeroom_students(
    state: &AssessmentState,
    classroom_id: Uuid,
    semester_id: Uuid,
    enrollments: &[EnrollmentSummary],
) -> Result<(Vec<HomeroomStudentDto>, i64, bool), AppError> {
    let enrollment_ids: Vec<Uuid> = enrollments.iter().map(|e| e.id).collect();
    let user_ids: Vec<Uuid> = enrollments
        .iter()
        .filter_map(|e| e.student_user_id)
        .collect();
    let (mut saved, raw_achievements, (activity_count, mut cocurriculars), profiles, is_locked) = tokio::try_join!(
        homeroom_records::find_by_enrollments(&state.pool, &enrollment_ids),
        state
            .academic
            .list_achievements(semester_id, &enrollment_ids),
        homeroom_extras::load_cocurriculars_for_class(
            &state.pool,
            classroom_id,
            semester_id,
            &enrollment_ids,
        ),
        state.profiles.find_by_user_ids(&user_ids),
        is_classroom_locked(state, &enrollment_ids),
    )?;
    let prefill_ids = collect_prefill_ids(enrollments, &saved);
    let attendance_map =
        homeroom_extras::get_attendance_counts_batch(&state.pool, &prefill_ids).await?;
    let mut achievements = group_achievements(raw_achievements);
    let students = assemble_students(
        enrollments,
        &profiles,
        &mut saved,
        &attendance_map,
        &mut achievements,
        &mut cocurriculars,
    );
    Ok((students, activity_count, is_locked))
}

pub(crate) async fn get_homeroom_data(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    classroom_id: Uuid,
    semester_id: Option<Uuid>,
) -> Result<HomeroomDataDto, AppError> {
    let semester = resolve_homeroom_semester(state.academic.as_ref(), semester_id).await?;
    ensure_homeroom_access(state, user, classroom_id, semester.id, HomeroomScope::Read).await?;
    let enrollments = state
        .enrollments
        .list_by_classroom(
            classroom_id,
            Some(semester.id),
            Some(HOMEROOM_ENROLLMENT_LIMIT),
        )
        .await?;
    let (students, activity_count, is_locked) =
        load_homeroom_students(state, classroom_id, semester.id, &enrollments).await?;
    Ok(HomeroomDataDto {
        classroom_id,
        semester_id: semester.id,
        is_even_semester: semester.is_even,
        is_locked,
        cocurricular_activity_count: activity_count,
        students,
    })
}
