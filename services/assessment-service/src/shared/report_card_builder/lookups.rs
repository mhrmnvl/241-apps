use std::collections::HashMap;

use service_kit::error::AppError;
use uuid::Uuid;

use crate::clients::academic_lookup::{ClassroomDetail, SemesterContext, StudentAchievement};
use crate::clients::enrollment_lookup::EnrollmentSummary;
use crate::clients::profile_lookup::ProfileSummary;
use crate::clients::student_identity::StudentPersonalDataSummary;
use crate::shared::grading::ReportCardScoreRow;
use crate::shared::report_card_assemble::AssembleContext;
use crate::shared::report_card_layout::{
    SubjectPlacementDto, class_name_with_words, phase_of_grade_level,
};
use crate::shared::report_card_types::{
    PrintedAchievementDto, ReportCardFormatSettingsDto, UnscoredSubjectDto,
};
use crate::shared::subject_places::load_subject_places;
use crate::state::AssessmentState;

pub(super) struct IdentityLookups {
    pub profiles: HashMap<Uuid, ProfileSummary>,
    pub personal_data: HashMap<Uuid, StudentPersonalDataSummary>,
    pub addresses: HashMap<Uuid, String>,
}

pub(super) fn group_achievements(
    rows: Vec<StudentAchievement>,
) -> HashMap<Uuid, Vec<PrintedAchievementDto>> {
    let mut out: HashMap<Uuid, Vec<PrintedAchievementDto>> = HashMap::new();
    for row in rows {
        out.entry(row.enrollment_id)
            .or_default()
            .push(PrintedAchievementDto {
                name: row.name,
                level: row.level_name,
                rank: row.rank,
                field: row.field_name,
            });
    }
    out
}

pub(super) async fn load_identity(
    state: &AssessmentState,
    enrollments: &[EnrollmentSummary],
    needed: bool,
) -> Result<IdentityLookups, AppError> {
    if !needed || enrollments.is_empty() {
        return Ok(IdentityLookups {
            profiles: HashMap::new(),
            personal_data: HashMap::new(),
            addresses: HashMap::new(),
        });
    }
    let user_ids: Vec<Uuid> = enrollments
        .iter()
        .filter_map(|e| e.student_user_id)
        .collect();
    let student_ids: Vec<Uuid> = enrollments.iter().map(|e| e.student_id).collect();
    let (profiles, bio_list, addresses) = tokio::try_join!(
        state.profiles.find_by_user_ids(&user_ids),
        state.students.find_personal_data(&student_ids),
        state.profiles.find_addresses_by_user_ids(&user_ids),
    )?;
    let personal_data = bio_list.into_iter().map(|b| (b.id, b)).collect();
    Ok(IdentityLookups {
        profiles,
        personal_data,
        addresses,
    })
}

pub(super) async fn load_places(
    state: &AssessmentState,
    submitted: &HashMap<Uuid, Vec<ReportCardScoreRow>>,
    class_subjects: &[UnscoredSubjectDto],
) -> Result<HashMap<Uuid, SubjectPlacementDto>, AppError> {
    let scored = submitted
        .values()
        .flatten()
        .map(|row| row.assessment_item.teaching_assignment.subject.id);
    let listed = class_subjects.iter().map(|subject| subject.subject_id);
    load_subject_places(state.academic.as_ref(), scored.chain(listed).collect()).await
}

pub(super) fn build_context(
    classroom: ClassroomDetail,
    sem_summary: Option<SemesterContext>,
    is_even_semester: bool,
    places: HashMap<Uuid, SubjectPlacementDto>,
    class_subjects: Vec<UnscoredSubjectDto>,
    settings: ReportCardFormatSettingsDto,
) -> AssembleContext {
    let is_even = sem_summary.as_ref().is_some_and(SemesterContext::is_even);
    let class_name = class_name_with_words(classroom.grade_name.as_deref(), classroom.grade_level)
        .or(classroom.name)
        .unwrap_or_else(|| classroom.code.clone());
    AssembleContext {
        class_name,
        class_code: classroom.code,
        phase: phase_of_grade_level(classroom.grade_level).map(str::to_owned),
        semester_label: if is_even {
            "2 (Genap)".to_owned()
        } else {
            "1 (Ganjil)".to_owned()
        },
        semester_name: if is_even {
            "Genap".to_owned()
        } else {
            "Ganjil".to_owned()
        },
        academic_year_name: sem_summary
            .and_then(|s| s.academic_year_name)
            .unwrap_or_else(|| "-".to_owned()),
        is_even_semester,
        places,
        class_subjects,
        settings,
    }
}
