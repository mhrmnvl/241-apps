use platform_core::gender::UserGender;
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::shared::conduct_words::default_conduct_words;
use crate::shared::rapor_layout::{ArrangeableSubject, ArrangedEntry};
use crate::shared::types::{
    CocurricularLevel, PredicateLetter, PredicateWord, PrintSchoolHeader, SignersDto,
};

pub type RekapScores = BTreeMap<String, BTreeMap<String, f64>>;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum RaporPrintPart {
    Sampul,
    Identitas,
    Nilai,
    #[default]
    Rapor,
    Rekap,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RaporFormatSettingsDto {
    pub print_place: Option<String>,
    #[schema(format = Date)]
    pub print_date: Option<String>,
    pub conduct_scale: Vec<PredicateWord>,
}

pub fn default_rapor_format_settings() -> RaporFormatSettingsDto {
    RaporFormatSettingsDto {
        print_place: None,
        print_date: None,
        conduct_scale: default_conduct_words(),
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PrintedSubjectDto {
    pub subject_id: Uuid,
    pub name: String,
    pub code: Option<String>,
    pub score: f64,
    pub letter: PredicateLetter,
    pub predicate_label: String,
    pub words: String,
    pub class_average: Option<f64>,
}

impl ArrangeableSubject for PrintedSubjectDto {
    fn subject_id(&self) -> Uuid {
        self.subject_id
    }

    fn subject_name(&self) -> &str {
        &self.name
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UnscoredSubjectDto {
    pub subject_id: Uuid,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PrintedExtracurricularDto {
    pub name: String,
    pub predicate: Option<String>,
    #[serde(default)]
    pub word: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PrintedPersonalityDto {
    pub aspect: String,
    pub description: String,
    pub letter: Option<PredicateLetter>,
    #[serde(default)]
    pub word: Option<String>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PrintedAbsenceDto {
    pub sick_days: i32,
    pub excused_days: i32,
    pub absent_days: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PrintedCocurricularDto {
    pub dimension: String,
    pub level: CocurricularLevel,
    pub predicate: String,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PrintedAchievementDto {
    pub name: String,
    pub level: Option<String>,
    pub rank: Option<String>,
    pub field: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StudentBiodataDto {
    pub birth_place: Option<String>,
    #[schema(format = Date)]
    pub birth_date: Option<String>,
    #[schema(value_type = Option<UserGender>)]
    pub gender: Option<String>,
    pub religion: Option<String>,
    pub family_status: Option<String>,
    pub child_order: Option<i32>,
    pub address: Option<String>,
    pub phone: Option<String>,
    pub previous_school: Option<String>,
    pub admitted_grade: Option<String>,
    pub admitted_at: Option<String>,
    pub father_name: Option<String>,
    pub mother_name: Option<String>,
    pub parent_address: Option<String>,
    pub father_job: Option<String>,
    pub mother_job: Option<String>,
    pub guardian_name: Option<String>,
    pub guardian_job: Option<String>,
    pub guardian_address: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PrintedStudentDto {
    pub is_draft: bool,
    pub unscored_subjects: Vec<UnscoredSubjectDto>,
    pub enrollment_id: Uuid,
    pub student_name: String,
    pub student_nis: String,
    pub student_nisn: Option<String>,
    pub class_name: String,
    pub class_code: String,
    pub phase: Option<String>,
    pub semester_label: String,
    pub semester_name: String,
    pub academic_year_name: String,
    pub subjects: Vec<ArrangedEntry<PrintedSubjectDto>>,
    pub total: f64,
    pub average: Option<f64>,
    pub rank: Option<i32>,
    pub class_size: usize,
    pub extracurriculars: Vec<PrintedExtracurricularDto>,
    pub personality: Vec<PrintedPersonalityDto>,
    pub absence: PrintedAbsenceDto,
    pub homeroom_note: Option<String>,
    #[serde(default)]
    pub cocurricular_note: Option<String>,
    #[serde(default)]
    pub cocurriculars: Vec<PrintedCocurricularDto>,
    #[serde(default)]
    pub achievements: Vec<PrintedAchievementDto>,
    #[serde(default)]
    pub rekap: RekapScores,
    #[serde(default)]
    pub biodata: StudentBiodataDto,
    pub promotion: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RaporPrintDataDto {
    pub school: PrintSchoolHeader,
    pub classroom_id: Uuid,
    pub semester_id: Uuid,
    pub is_even_semester: bool,
    pub settings: RaporFormatSettingsDto,
    pub signers: SignersDto,
    pub students: Vec<PrintedStudentDto>,
}
