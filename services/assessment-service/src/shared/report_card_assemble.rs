use std::collections::HashMap;

use service_kit::error::AppError;
use uuid::Uuid;

use crate::shared::conduct_words::word_of;
use crate::shared::grading::{class_averages, competition_rank, round2};
use crate::shared::report_card_layout::{
    SubjectPlacementDto, arrange_subjects, number_to_indonesian_words,
};
pub(crate) use crate::shared::report_card_personal_data::{
    ReportCardExtracurricularInput, ReportCardHomeroomRecord, ReportCardStudentInput,
    ReportCardStudentSubjectInput, cocurricular_predicate, personal_data_of,
};
use crate::shared::report_card_types::{
    PrintedExtracurricularDto, PrintedPersonalityDto, PrintedStudentDto, PrintedSubjectDto,
    ReportCardFormatSettingsDto, UnscoredSubjectDto,
};
use crate::shared::types::{PredicateWord, PromotionStatus};

pub(crate) const PERSONALITY_ASPECTS: [(&str, &str); 3] = [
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
pub(crate) struct AssembleContext {
    pub class_name: String,
    pub class_code: String,
    pub phase: Option<String>,
    pub semester_label: String,
    pub semester_name: String,
    pub academic_year_name: String,
    pub is_even_semester: bool,
    pub places: HashMap<Uuid, SubjectPlacementDto>,
    pub class_subjects: Vec<UnscoredSubjectDto>,
    pub settings: ReportCardFormatSettingsDto,
}

fn class_averages_by_subject(students: &[ReportCardStudentInput]) -> HashMap<Uuid, f64> {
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

fn promotion_line(record: &ReportCardHomeroomRecord, is_even_semester: bool) -> Option<String> {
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
    subjects: &[ReportCardStudentSubjectInput],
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
    items: &[ReportCardExtracurricularInput],
    words: &[PredicateWord],
) -> Vec<PrintedExtracurricularDto> {
    items
        .iter()
        .map(|item| PrintedExtracurricularDto {
            name: item.name.clone(),
            predicate: item.grade.map(|grade| grade.as_str().to_owned()),
            word: word_of(item.grade, words),
            description: item.description.clone(),
        })
        .collect()
}

pub(crate) fn build_personality(
    record: &ReportCardHomeroomRecord,
    words: &[PredicateWord],
) -> Vec<PrintedPersonalityDto> {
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
            word: word_of(letter, words),
        })
        .collect()
}

fn assemble_one(
    student: ReportCardStudentInput,
    average: Option<f64>,
    rank: Option<i32>,
    class_size: usize,
    class_averages: &HashMap<Uuid, f64>,
    context: &AssembleContext,
) -> Result<PrintedStudentDto, AppError> {
    let printed = build_printed_subjects(&student.subjects, class_averages)?;
    let total = round2(printed.iter().map(|s| s.score).sum());
    let unscored_subjects = context
        .class_subjects
        .iter()
        .filter(|gs| !printed.iter().any(|s| s.subject_id == gs.subject_id))
        .cloned()
        .collect();
    let words = &context.settings.conduct_scale;
    let extracurriculars = build_extracurriculars(&student.record.extracurriculars, words);
    let personality = build_personality(&student.record, words);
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
        subjects: arrange_subjects(printed, &context.places),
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
        recap: student.recap,
        personal_data: student.personal_data,
        promotion,
    })
}

pub(crate) fn assemble_report_card(
    students: Vec<ReportCardStudentInput>,
    context: &AssembleContext,
) -> Result<Vec<PrintedStudentDto>, AppError> {
    let sub_avgs = class_averages_by_subject(&students);
    let score_lists: Vec<Vec<(Uuid, f64)>> = students
        .iter()
        .map(|s| {
            s.subjects
                .iter()
                .map(|x| (x.subject_id, x.score_value))
                .collect()
        })
        .collect();
    let averages = class_averages(&score_lists);
    let ranks = competition_rank(&averages);
    let n = students.len();
    students
        .into_iter()
        .zip(averages)
        .zip(ranks)
        .map(|((s, avg), rank)| assemble_one(s, avg, rank, n, &sub_avgs, context))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::report_card_types::{
        PrintedAbsenceDto, RecapScores, StudentPersonalDataDto, default_report_card_format_settings,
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
            places: HashMap::new(),
            class_subjects: vec![
                UnscoredSubjectDto {
                    subject_id: sub_id,
                    name: "Fikih".to_owned(),
                },
                UnscoredSubjectDto {
                    subject_id: unscored_id,
                    name: "IPA".to_owned(),
                },
            ],
            settings: default_report_card_format_settings(),
        }
    }

    fn sample_input(sub_id: Uuid) -> ReportCardStudentInput {
        ReportCardStudentInput {
            enrollment_id: Uuid::new_v4(),
            student_name: "Ahmad".to_owned(),
            student_nis: "1001".to_owned(),
            student_nisn: None,
            subjects: vec![ReportCardStudentSubjectInput {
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
            recap: RecapScores::new(),
            personal_data: StudentPersonalDataDto::default(),
            record: ReportCardHomeroomRecord {
                extracurriculars: vec![ReportCardExtracurricularInput {
                    name: "Pramuka".to_owned(),
                    grade: Some(PredicateLetter::A),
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
    fn assemble_report_card_computes_words_averages_ranks_and_promotion() {
        let sub_id = Uuid::new_v4();
        let ctx = sample_context(sub_id, Uuid::new_v4());
        let rows = assemble_report_card(vec![sample_input(sub_id)], &ctx)
            .ok()
            .unwrap_or_default();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].subjects[0].subject.words, "sembilan puluh");
        assert_eq!(rows[0].subjects[0].subject.class_average, Some(90.0));
        assert_eq!(rows[0].unscored_subjects.len(), 1);
        assert_eq!(
            rows[0].extracurriculars[0].word.as_deref(),
            Some("Sangat baik")
        );
        assert_eq!(rows[0].promotion.as_deref(), Some("Naik ke kelas VIII"));
    }
}
