use std::collections::HashMap;

use uuid::Uuid;

use crate::clients::academic_lookup::StudentAchievement;
use crate::clients::enrollment_lookup::EnrollmentSummary;
use crate::clients::profile_lookup::ProfileSummary;
use crate::clients::student_identity::ParentContactDto;
use crate::modules::homeroom::domain::{cmp_name, format_achievement_note};
use crate::modules::homeroom::dto::{
    HomeroomAchievementDto, HomeroomCocurricularDto, HomeroomStudentDto,
};
use crate::modules::homeroom::repo::homeroom_records::StoredHomeroomRecord;
use crate::shared::report_card_types::PrintedAbsenceDto;

pub(super) fn group_achievements(
    rows: Vec<StudentAchievement>,
) -> HashMap<Uuid, Vec<HomeroomAchievementDto>> {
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
    parent_contacts: Vec<ParentContactDto>,
    saved: Option<StoredHomeroomRecord>,
    prefill: PrintedAbsenceDto,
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
        parent_contacts,
        achievements,
        cocurriculars,
        extracurriculars: saved
            .as_ref()
            .map_or_default(|r| r.extracurriculars.clone()),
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

pub(super) fn assemble_students(
    enrollments: &[EnrollmentSummary],
    profiles: &HashMap<Uuid, ProfileSummary>,
    contacts: &mut HashMap<Uuid, Vec<ParentContactDto>>,
    saved: &mut HashMap<Uuid, StoredHomeroomRecord>,
    attendance_map: &HashMap<Uuid, PrintedAbsenceDto>,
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
                contacts.remove(&enr.student_id).unwrap_or_default(),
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
