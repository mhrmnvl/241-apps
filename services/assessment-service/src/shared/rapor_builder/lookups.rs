use std::collections::HashMap;

use platform_core::error::AppError;
use uuid::Uuid;

use crate::platform::academic_lookup::{
    ClassroomSummary, SemesterSummary, StudentAchievement, SubjectPlacementRef,
};
use crate::platform::enrollment_lookup::EnrollmentSummary;
use crate::platform::profile_lookup::ProfileSummary;
use crate::platform::student_identity::StudentPersonalDataSummary;
use crate::shared::rapor_assemble::AssembleContext;
use crate::shared::rapor_layout::{SubjectPlacement, class_name_with_words, phase_of_grade_level};
use crate::shared::rapor_types::{
    PrintedAchievementDto, RaporFormatSettingsDto, UnscoredSubjectDto,
};
use crate::state::AssessmentState;

pub(super) struct IdentitasLookups {
    pub profiles: HashMap<Uuid, ProfileSummary>,
    pub biodata: HashMap<Uuid, StudentPersonalDataSummary>,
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

pub(super) async fn load_identitas(
    state: &AssessmentState,
    enrollments: &[EnrollmentSummary],
    needed: bool,
) -> Result<IdentitasLookups, AppError> {
    if !needed || enrollments.is_empty() {
        return Ok(IdentitasLookups {
            profiles: HashMap::new(),
            biodata: HashMap::new(),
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
    let biodata = bio_list.into_iter().map(|b| (b.id, b)).collect();
    Ok(IdentitasLookups {
        profiles,
        biodata,
        addresses,
    })
}

pub(super) async fn load_grade_layout(
    state: &AssessmentState,
    grade_id: Option<Uuid>,
) -> Result<(HashMap<Uuid, SubjectPlacement>, Vec<UnscoredSubjectDto>), AppError> {
    let Some(gid) = grade_id else {
        return Ok((HashMap::new(), Vec::new()));
    };
    let rows: Vec<SubjectPlacementRef> = state.academic.list_subject_layout(gid).await?;
    if rows.is_empty() {
        return Ok((HashMap::new(), Vec::new()));
    }
    let ids: Vec<Uuid> = rows.iter().map(|r| r.subject_id).collect();
    let subjects = state.academic.list_subjects(&ids).await?;
    let grade_subjects = subjects
        .into_iter()
        .map(|s| UnscoredSubjectDto {
            subject_id: s.id,
            name: s.name,
        })
        .collect();
    let layouts = rows
        .into_iter()
        .map(|r| {
            (
                r.subject_id,
                SubjectPlacement {
                    parent_label: r.parent_label,
                    sort_order: r.sort_order,
                },
            )
        })
        .collect();
    Ok((layouts, grade_subjects))
}

pub(super) fn build_context(
    classroom: ClassroomSummary,
    sem_summary: Option<SemesterSummary>,
    is_even_semester: bool,
    layouts: HashMap<Uuid, SubjectPlacement>,
    grade_subjects: Vec<UnscoredSubjectDto>,
    settings: RaporFormatSettingsDto,
) -> AssembleContext {
    let is_even = sem_summary
        .as_ref()
        .and_then(|s| s.type_name.as_deref())
        .is_some_and(|n| n.to_ascii_lowercase().contains("genap"));
    let class_name = class_name_with_words(classroom.grade_name.as_deref(), classroom.grade_level)
        .or_else(|| classroom.name.clone())
        .or_else(|| classroom.code.clone())
        .unwrap_or_else(|| "-".to_owned());
    AssembleContext {
        class_name,
        class_code: classroom
            .code
            .or(classroom.name)
            .unwrap_or_else(|| "-".to_owned()),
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
        layouts,
        grade_subjects,
        settings,
    }
}
