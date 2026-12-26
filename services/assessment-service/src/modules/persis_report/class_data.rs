use std::collections::{BTreeSet, HashMap, HashSet};

use service_kit::error::AppError;
use service_kit::ids::dedup_uuids;
use uuid::Uuid;

use super::domain::{class_key, name_key};
use super::package::PersisPackage;
use crate::clients::academic_lookup::TeachingAssignmentDetail;
use crate::shared::grading_rdm::round_half_up;
use crate::shared::report_card_builder::build_live_report_card;
use crate::shared::report_card_types::{PrintedStudentDto, ReportCardPrintPart};
use crate::shared::types::CocurricularLevel;
use crate::state::AssessmentState;

pub(super) struct ClassStudent {
    pub number: String,
    pub name: String,
    pub scores: HashMap<String, i32>,
    pub cocurricular_level: Option<CocurricularLevel>,
}

pub(super) struct ClassData {
    pub semester_id: Uuid,
    pub class_code: String,
    pub academic_year: String,
    pub semester: &'static str,
    pub students: Vec<ClassStudent>,
    pub teachers: HashMap<String, String>,
    pub subjects: HashSet<String>,
}

fn to_class_student(student: PrintedStudentDto) -> ClassStudent {
    ClassStudent {
        number: student.student_nis,
        name: student.student_name,
        scores: student
            .subjects
            .into_iter()
            .map(|entry| {
                (
                    name_key(&entry.subject.name),
                    round_half_up(entry.subject.score),
                )
            })
            .collect(),
        cocurricular_level: student.cocurriculars.first().map(|entry| entry.level),
    }
}

async fn teacher_names(
    state: &AssessmentState,
    assignments: &[TeachingAssignmentDetail],
) -> Result<HashMap<String, String>, AppError> {
    let user_ids = dedup_uuids(
        assignments
            .iter()
            .filter_map(|entry| entry.employee_user_id),
    );
    let profiles = state.profiles.find_by_user_ids(&user_ids).await?;
    Ok(assignments
        .iter()
        .filter_map(|entry| {
            let profile = profiles.get(&entry.employee_user_id?)?;
            Some((name_key(&entry.subject_name), profile.name.clone()))
        })
        .collect())
}

pub(super) async fn load_class(
    state: &AssessmentState,
    classroom_id: Uuid,
) -> Result<ClassData, AppError> {
    let report =
        build_live_report_card(state, classroom_id, None, None, ReportCardPrintPart::Report)
            .await?;
    let academic = state.academic.as_ref();
    let classroom_ids = [classroom_id];
    let (classrooms, semester, assignments) = tokio::try_join!(
        academic.list_classrooms(&classroom_ids),
        academic.find_semester(report.semester_id),
        academic.list_teaching_assignments_by_classroom(classroom_id, report.semester_id),
    )?;
    let students: Vec<ClassStudent> = report.students.into_iter().map(to_class_student).collect();
    let taught = assignments
        .iter()
        .map(|entry| name_key(&entry.subject_name));
    let scored = students
        .iter()
        .flat_map(|student| student.scores.keys().cloned());
    Ok(ClassData {
        semester_id: report.semester_id,
        class_code: classrooms
            .into_iter()
            .next()
            .map_or_default(|found| found.code),
        academic_year: semester
            .and_then(|found| found.academic_year_name)
            .unwrap_or_default(),
        semester: if report.is_even_semester {
            "Genap"
        } else {
            "Ganjil"
        },
        subjects: taught.chain(scored).collect(),
        teachers: teacher_names(state, &assignments).await?,
        students,
    })
}

fn joined<'a>(names: impl Iterator<Item = &'a str>) -> String {
    let names: Vec<&str> = names.collect();
    if names.is_empty() {
        "-".to_owned()
    } else {
        names.join(", ")
    }
}

pub(super) fn ensure_same_class(
    package: &PersisPackage,
    class: &ClassData,
) -> Result<(), AppError> {
    if class_key(&package.class_name) != class_key(&class.class_code)
        || name_key(&package.semester) != name_key(class.semester)
        || name_key(&package.academic_year) != name_key(&class.academic_year)
    {
        return Err(AppError::bad_request("PERSIS_PACKAGE_OTHER_CLASS")
            .with("packageClass", &package.class_name)
            .with("packageSemester", &package.semester)
            .with("packageYear", &package.academic_year)
            .with("classCode", &class.class_code)
            .with("semester", class.semester)
            .with("academicYear", &class.academic_year));
    }
    let in_package: BTreeSet<&str> = package.student_numbers.iter().map(String::as_str).collect();
    let in_class: BTreeSet<&str> = class
        .students
        .iter()
        .map(|student| student.number.as_str())
        .collect();
    if in_package == in_class {
        return Ok(());
    }
    let missing = class
        .students
        .iter()
        .filter(|student| !in_package.contains(student.number.as_str()))
        .map(|student| {
            if student.number.is_empty() {
                student.name.as_str()
            } else {
                student.number.as_str()
            }
        });
    Err(AppError::bad_request("PERSIS_PACKAGE_STUDENTS_DIFFER")
        .with(
            "onlyInPackage",
            joined(in_package.difference(&in_class).copied()),
        )
        .with("onlyInClass", joined(missing)))
}
