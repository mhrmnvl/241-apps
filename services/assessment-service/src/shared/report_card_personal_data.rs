use crate::clients::profile_lookup::ProfileSummary;
use crate::clients::student_identity::StudentPersonalDataSummary;
use crate::shared::report_card_types::{
    PrintedAbsenceDto, PrintedAchievementDto, PrintedCocurricularDto, RecapScores,
    StudentPersonalDataDto,
};
use crate::shared::types::{CocurricularLevel, PredicateLetter, PromotionStatus};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ReportCardExtracurricularInput {
    pub name: String,
    pub grade: Option<PredicateLetter>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct ReportCardHomeroomRecord {
    pub extracurriculars: Vec<ReportCardExtracurricularInput>,
    pub worship_conduct: Option<PredicateLetter>,
    pub moral_conduct: Option<PredicateLetter>,
    pub diligence: Option<PredicateLetter>,
    pub sick_days: Option<i32>,
    pub excused_days: Option<i32>,
    pub absent_days: Option<i32>,
    pub homeroom_note: Option<String>,
    pub cocurricular_note: Option<String>,
    pub promotion_status: Option<PromotionStatus>,
    pub promotion_target: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ReportCardStudentSubjectInput {
    pub subject_id: Uuid,
    pub name: String,
    pub code: Option<String>,
    pub score_value: f64,
    pub predicate: PredicateLetter,
    pub description: String,
}

#[derive(Debug, Clone)]
pub(crate) struct ReportCardStudentInput {
    pub enrollment_id: Uuid,
    pub student_name: String,
    pub student_nis: String,
    pub student_nisn: Option<String>,
    pub subjects: Vec<ReportCardStudentSubjectInput>,
    pub absence: PrintedAbsenceDto,
    pub achievements: Vec<PrintedAchievementDto>,
    pub cocurriculars: Vec<PrintedCocurricularDto>,
    pub recap: RecapScores,
    pub personal_data: StudentPersonalDataDto,
    pub record: ReportCardHomeroomRecord,
}

pub(crate) const fn cocurricular_predicate(level: CocurricularLevel) -> &'static str {
    match level {
        CocurricularLevel::Sb => "sangat baik",
        CocurricularLevel::B => "baik",
        CocurricularLevel::C => "cukup",
        CocurricularLevel::K => "perlu bimbingan",
    }
}

fn non_empty_str(raw: &str) -> Option<String> {
    if raw.is_empty() {
        None
    } else {
        Some(raw.to_owned())
    }
}

pub(crate) fn personal_data_of(
    profile: Option<&ProfileSummary>,
    student: Option<&StudentPersonalDataSummary>,
    address: Option<&str>,
) -> StudentPersonalDataDto {
    let addr = address.map(str::to_owned);
    let guardian_address = student
        .and_then(|s| s.guardian.as_ref())
        .and_then(|_| addr.clone());
    StudentPersonalDataDto {
        birth_place: profile.and_then(|p| non_empty_str(&p.birth_place)),
        birth_date: profile.and_then(|p| non_empty_str(&p.birth_date)),
        gender: profile.map(|p| {
            if p.gender == "FEMALE" {
                "Perempuan".to_owned()
            } else {
                "Laki-laki".to_owned()
            }
        }),
        religion: profile.and_then(|p| p.religion_name.clone()),
        family_status: student.and_then(|s| s.family_status.clone()),
        child_order: student.and_then(|s| s.child_order),
        address: addr.clone(),
        phone: profile.and_then(|p| p.phone.clone()),
        previous_school: student.and_then(|s| s.previous_school_name.clone()),
        admitted_grade: student.and_then(|s| s.admitted_grade_name.clone()),
        admitted_at: student.and_then(|s| s.admitted_at).map(|d| d.to_string()),
        father_name: student.and_then(|s| s.father.as_ref().map(|f| f.name.clone())),
        mother_name: student.and_then(|s| s.mother.as_ref().map(|m| m.name.clone())),
        parent_address: addr,
        father_job: student.and_then(|s| s.father.as_ref().and_then(|f| f.occupation.clone())),
        mother_job: student.and_then(|s| s.mother.as_ref().and_then(|m| m.occupation.clone())),
        guardian_name: student.and_then(|s| s.guardian.as_ref().map(|g| g.name.clone())),
        guardian_job: student.and_then(|s| s.guardian.as_ref().and_then(|g| g.occupation.clone())),
        guardian_address,
    }
}
