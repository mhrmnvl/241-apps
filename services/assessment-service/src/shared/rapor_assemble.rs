use std::collections::HashMap;

use platform_core::error::AppError;
use uuid::Uuid;

use crate::shared::grading::{dense_rank, round2};
pub use crate::shared::rapor_biodata::{
    RaporExtracurricularInput, RaporHomeroomRecord, RaporStudentInput, RaporStudentSubjectInput,
    biodata_of, cocurricular_predicate,
};
use crate::shared::rapor_layout::{
    SubjectPlacement, arrange_subjects, band_for_score, number_to_indonesian_words,
};
use crate::shared::rapor_types::{
    PrintedExtracurricularDto, PrintedPersonalityDto, PrintedStudentDto, PrintedSubjectDto,
    RaporFormatSettingsDto, UnscoredSubjectDto,
};
use crate::shared::types::PromotionStatus;

pub const PERSONALITY_ASPECTS: [(&str, &str); 3] = [
    (
        "Ibadah",
        "menjalankan ibadah wajib dan sunnah, seperti shalat berjamaah, infaq, dan pengajian",
    ),
    (
        "Akhlak",
        "bersikap santun dalam ucapan dan perbuatan serta disiplin menaati tata tertib madrasah",
    ),
    (
        "Kerajinan",
        "belajar dengan sungguh-sungguh, mengerjakan tugas dan PR tepat waktu, serta aktif di kelas",
    ),
];

#[derive(Debug, Clone)]
pub struct AssembleContext {
    pub class_name: String,
    pub class_code: String,
    pub phase: Option<String>,
    pub semester_label: String,
    pub semester_name: String,
    pub academic_year_name: String,
    pub is_even_semester: bool,
    pub layouts: HashMap<Uuid, SubjectPlacement>,
    pub grade_subjects: Vec<UnscoredSubjectDto>,
    pub settings: RaporFormatSettingsDto,
}

fn class_averages_by_subject(students: &[RaporStudentInput]) -> HashMap<Uuid, f64> {
    let mut totals: HashMap<Uuid, (f64, u32)> = HashMap::new();
    for student in students {
        for subject in &student.subjects {
            let entry = totals.entry(subject.subject_id).or_insert((0.0, 0));
            entry.0 += subject.score_value;
            entry.1 = entry.1.saturating_add(1);
        }
    }
    totals
        .into_iter()
        .filter(|(_, (_, count))| *count > 0)
        .map(|(subject_id, (sum, count))| (subject_id, round2(sum / f64::from(count))))
        .collect()
}

fn promotion_line(record: &RaporHomeroomRecord, is_even_semester: bool) -> Option<String> {
    if !is_even_semester {
        return None;
    }
    let status = record.promotion_status?;
    let target = record.promotion_target.as_deref().unwrap_or("-");
    let prefix = match status {
        PromotionStatus::Promoted => "Naik ke kelas",
        PromotionStatus::Retained => "Tinggal di kelas",
    };
    Some(format!("{prefix} {target}"))
}

fn build_printed_subjects(
    subjects: &[RaporStudentSubjectInput],
    class_averages: &HashMap<Uuid, f64>,
) -> Result<Vec<PrintedSubjectDto>, AppError> {
    let mut printed = Vec::with_capacity(subjects.len());
    for subject in subjects {
        printed.push(PrintedSubjectDto {
            subject_id: subject.subject_id,
            name: subject.name.clone(),
            code: subject.code.clone(),
            score: subject.score_value,
            letter: subject.predicate,
            predicate_label: subject.description.clone(),
            words: number_to_indonesian_words(subject.score_value)?,
            class_average: class_averages.get(&subject.subject_id).copied(),
        });
    }
    Ok(printed)
}

fn build_extracurriculars(
    items: &[RaporExtracurricularInput],
    settings: &RaporFormatSettingsDto,
) -> Vec<PrintedExtracurricularDto> {
    items
        .iter()
        .map(|item| PrintedExtracurricularDto {
            name: item.name.clone(),
            predicate: match item.score {
                Some(score) => Some(band_for_score(score, &settings.conduct_scale).label),
                None => item.grade.map(|g| g.as_str().to_owned()),
            },
            description: item.description.clone(),
        })
        .collect()
}

fn build_personality(record: &RaporHomeroomRecord) -> Vec<PrintedPersonalityDto> {
    let letters = [
        record.worship_conduct,
        record.moral_conduct,
        record.diligence,
    ];
    PERSONALITY_ASPECTS
        .iter()
        .zip(letters)
        .map(|((aspect, description), letter)| PrintedPersonalityDto {
            aspect: (*aspect).to_owned(),
            description: (*description).to_owned(),
            letter,
        })
        .collect()
}

fn student_average(subjects: &[RaporStudentSubjectInput]) -> Option<f64> {
    let count = u32::try_from(subjects.len()).ok().filter(|&n| n > 0)?;
    let sum: f64 = subjects.iter().map(|s| s.score_value).sum();
    Some(round2(sum / f64::from(count)))
}

fn assemble_one(
    student: RaporStudentInput,
    average: Option<f64>,
    rank: Option<i32>,
    class_size: usize,
    class_averages: &HashMap<Uuid, f64>,
    context: &AssembleContext,
) -> Result<PrintedStudentDto, AppError> {
    let printed = build_printed_subjects(&student.subjects, class_averages)?;
    let total = round2(printed.iter().map(|s| s.score).sum());
    let unscored_subjects = context
        .grade_subjects
        .iter()
        .filter(|gs| !printed.iter().any(|s| s.subject_id == gs.subject_id))
        .cloned()
        .collect();
    let extracurriculars =
        build_extracurriculars(&student.record.extracurriculars, &context.settings);
    let personality = build_personality(&student.record);
    let promotion = promotion_line(&student.record, context.is_even_semester);
    Ok(PrintedStudentDto {
        is_draft: true,
        unscored_subjects,
        enrollment_id: student.enrollment_id,
        student_name: student.student_name,
        student_nis: student.student_nis,
        student_nisn: student.student_nisn,
        class_name: context.class_name.clone(),
        class_code: context.class_code.clone(),
        phase: context.phase.clone(),
        semester_label: context.semester_label.clone(),
        semester_name: context.semester_name.clone(),
        academic_year_name: context.academic_year_name.clone(),
        subjects: arrange_subjects(printed, &context.layouts),
        total,
        average,
        rank,
        class_size,
        extracurriculars,
        personality,
        absence: student.absence,
        homeroom_note: student.record.homeroom_note,
        cocurricular_note: student.record.cocurricular_note,
        cocurriculars: student.cocurriculars,
        achievements: student.achievements,
        rekap: student.rekap,
        biodata: student.biodata,
        promotion,
    })
}

pub fn assemble_rapor(
    students: Vec<RaporStudentInput>,
    context: &AssembleContext,
) -> Result<Vec<PrintedStudentDto>, AppError> {
    let class_averages = class_averages_by_subject(&students);
    let averages: Vec<Option<f64>> = students
        .iter()
        .map(|student| student_average(&student.subjects))
        .collect();
    let ranks = dense_rank(&averages);
    let class_size = students.len();
    let mut out = Vec::with_capacity(class_size);
    for ((student, average), rank) in students.into_iter().zip(averages).zip(ranks) {
        out.push(assemble_one(
            student,
            average,
            rank,
            class_size,
            &class_averages,
            context,
        )?);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::rapor_types::{
        PrintedAbsenceDto, RekapScores, StudentBiodataDto, default_rapor_format_settings,
    };
    use crate::shared::types::PredicateLetter;

    fn sample_context(sub_id: Uuid, unscored_id: Uuid) -> AssembleContext {
        AssembleContext {
            class_name: "Kelas 7 (Tujuh)".to_owned(),
            class_code: "7A".to_owned(),
            phase: Some("D".to_owned()),
            semester_label: "2 (Genap)".to_owned(),
            semester_name: "Genap".to_owned(),
            academic_year_name: "2026/2027".to_owned(),
            is_even_semester: true,
            layouts: HashMap::new(),
            grade_subjects: vec![
                UnscoredSubjectDto {
                    subject_id: sub_id,
                    name: "Fikih".to_owned(),
                },
                UnscoredSubjectDto {
                    subject_id: unscored_id,
                    name: "IPA".to_owned(),
                },
            ],
            settings: default_rapor_format_settings(),
        }
    }

    fn sample_input(sub_id: Uuid) -> RaporStudentInput {
        RaporStudentInput {
            enrollment_id: Uuid::new_v4(),
            student_name: "Ahmad".to_owned(),
            student_nis: "1001".to_owned(),
            student_nisn: None,
            subjects: vec![RaporStudentSubjectInput {
                subject_id: sub_id,
                name: "Fikih".to_owned(),
                code: Some("FQH".to_owned()),
                score_value: 90.0,
                predicate: PredicateLetter::A,
                description: "Sangat baik".to_owned(),
            }],
            absence: PrintedAbsenceDto::default(),
            achievements: Vec::new(),
            cocurriculars: Vec::new(),
            rekap: RekapScores::new(),
            biodata: StudentBiodataDto::default(),
            record: RaporHomeroomRecord {
                extracurriculars: vec![RaporExtracurricularInput {
                    name: "Pramuka".to_owned(),
                    score: Some(92.0),
                    grade: None,
                    description: None,
                }],
                worship_conduct: Some(PredicateLetter::A),
                promotion_status: Some(PromotionStatus::Promoted),
                promotion_target: Some("VIII".to_owned()),
                ..Default::default()
            },
        }
    }

    #[test]
    fn assemble_rapor_computes_words_averages_ranks_and_promotion() {
        let sub_id = Uuid::new_v4();
        let ctx = sample_context(sub_id, Uuid::new_v4());
        let rows = assemble_rapor(vec![sample_input(sub_id)], &ctx)
            .ok()
            .unwrap_or_default();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].subjects[0].subject.words, "sembilan puluh");
        assert_eq!(rows[0].subjects[0].subject.class_average, Some(90.0));
        assert_eq!(rows[0].unscored_subjects.len(), 1);
        assert_eq!(
            rows[0].extracurriculars[0].predicate.as_deref(),
            Some("Sangat Baik")
        );
        assert_eq!(rows[0].promotion.as_deref(), Some("Naik ke kelas VIII"));
    }
}
