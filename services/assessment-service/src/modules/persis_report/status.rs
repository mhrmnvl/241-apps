use std::collections::{BTreeMap, HashMap};

use super::class_data::ClassData;
use super::domain::{PersisReportSetting, TAHFIZ_SUBJECT, name_key, program_category};
use super::dtos::{PersisProgramStatusDto, PersisSubjectState, PersisSubjectStatusDto};
use super::package::PersisPackage;
use super::workbook::CategoriesByProgram;

pub(super) fn scores_of<'a>(class: &'a ClassData, source: &str) -> HashMap<&'a str, i32> {
    let key = name_key(source);
    class
        .students
        .iter()
        .filter_map(|student| Some((student.number.as_str(), *student.scores.get(&key)?)))
        .collect()
}

pub(super) fn subject_status(
    persis_name: &str,
    class: &ClassData,
    setting: &PersisReportSetting,
) -> PersisSubjectStatusDto {
    let total = class.students.len();
    let source = setting.source_subject(persis_name);
    let taught = source.filter(|name| class.subjects.contains(&name_key(name)));
    let scored = taught.map_or(0, |name| scores_of(class, name).len());
    let state = if taught.is_none() {
        PersisSubjectState::Unmapped
    } else if scored == total {
        PersisSubjectState::Ready
    } else {
        PersisSubjectState::Incomplete
    };
    PersisSubjectStatusDto {
        persis_name: persis_name.to_owned(),
        source_subject: source.map(str::to_owned),
        teacher: taught.and_then(|name| class.teachers.get(&name_key(name)).cloned()),
        scored,
        total,
        state,
    }
}

pub(super) fn program_categories<'a>(
    package: &'a PersisPackage,
    class: &'a ClassData,
    setting: &PersisReportSetting,
) -> CategoriesByProgram<'a> {
    let tahfiz = setting
        .source_subject(TAHFIZ_SUBJECT)
        .map_or_default(|source| scores_of(class, source));
    package
        .programs
        .iter()
        .filter(|program| program.applicable)
        .map(|program| {
            let by_number = class
                .students
                .iter()
                .filter_map(|student| {
                    let number = student.number.as_str();
                    let score = tahfiz.get(number).copied();
                    program_category(&program.name, score, student.cocurricular_level, setting)
                        .map(|category| (number, category))
                })
                .collect();
            (program.code.as_str(), by_number)
        })
        .collect()
}

pub(super) fn program_statuses(
    package: &PersisPackage,
    categories: &CategoriesByProgram<'_>,
) -> Vec<PersisProgramStatusDto> {
    package
        .programs
        .iter()
        .filter_map(|program| {
            let mut counts = BTreeMap::new();
            for category in categories.get(program.code.as_str())?.values() {
                *counts.entry((*category).to_owned()).or_default() += 1;
            }
            Some(PersisProgramStatusDto {
                name: program.name.clone(),
                counts,
            })
        })
        .collect()
}
