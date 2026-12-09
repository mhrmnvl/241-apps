use std::collections::{HashMap, HashSet};

use uuid::Uuid;

use super::dtos::{
    AcademicPublicExtracurricularDto, AcademicPublicGradeDto, AcademicPublicSummaryDto,
    AcademicPublicYearDto, RawAcademicPublicSummary, RawActiveClassroom, RawActiveCurriculum,
    RawActiveExtracurricular, RawActiveSubject, RawGradeAcademicYear, RawGradeSubjectLayout,
};
use super::subject_groups::{
    build_subject_groups, cmp_name, group_layouts_by_grade, resolve_grade_curriculum,
};
use crate::shared::classroom_display::classroom_display_name;

fn count_as_i64(len: usize) -> i64 {
    i64::try_from(len).unwrap_or(i64::MAX)
}

fn build_active_subject_map(subjects: &[RawActiveSubject]) -> HashMap<Uuid, &RawActiveSubject> {
    subjects
        .iter()
        .filter(|subject| !subject.is_deleted)
        .map(|subject| (subject.id, subject))
        .collect()
}

fn resolve_curricula(
    sorted_grade_years: &[&RawGradeAcademicYear],
    active_curricula: &[RawActiveCurriculum],
) -> Vec<String> {
    let mut names = Vec::new();
    let mut seen = HashSet::new();
    for row in sorted_grade_years {
        let Some(cur) = row
            .curriculum
            .as_ref()
            .filter(|cur| cur.is_active && !cur.is_deleted)
        else {
            continue;
        };
        if seen.insert(cur.name.as_str()) {
            names.push(cur.name.clone());
        }
    }
    if !names.is_empty() {
        return names;
    }
    for cur in active_curricula {
        if seen.insert(cur.name.as_str()) {
            names.push(cur.name.clone());
        }
    }
    names
}

fn format_classrooms(classrooms: &[RawActiveClassroom]) -> Vec<String> {
    let mut items: Vec<(i32, String)> = classrooms
        .iter()
        .map(|classroom| {
            let display = classroom_display_name(
                Some(classroom.code.as_str()),
                classroom.name.as_deref(),
                Some(classroom.grade_name.as_str()),
            );
            let label = if display.is_empty() {
                classroom.code.clone()
            } else {
                display
            };
            (classroom.grade_level, label)
        })
        .collect();
    items.sort_by(|left, right| {
        left.0
            .cmp(&right.0)
            .then_with(|| cmp_name(&left.1, &right.1))
    });
    items.into_iter().map(|(_, label)| label).collect()
}

fn format_extracurriculars(
    extracurriculars: &[RawActiveExtracurricular],
) -> Vec<AcademicPublicExtracurricularDto> {
    let mut sorted: Vec<&RawActiveExtracurricular> = extracurriculars.iter().collect();
    sorted.sort_by(|left, right| cmp_name(&left.name, &right.name));
    sorted
        .into_iter()
        .map(|item| AcademicPublicExtracurricularDto {
            id: item.id,
            name: item.name.clone(),
            description: item.description.clone(),
        })
        .collect()
}

fn build_grades(
    sorted_grade_years: &[&RawGradeAcademicYear],
    layouts_by_grade: &HashMap<Uuid, Vec<&RawGradeSubjectLayout>>,
    active_subjects_by_id: &HashMap<Uuid, &RawActiveSubject>,
) -> (Vec<AcademicPublicGradeDto>, i64) {
    let mut displayed_subject_ids = HashSet::new();
    let grades = sorted_grade_years
        .iter()
        .map(|row| {
            let (curriculum_name, active_curriculum_subjects) =
                resolve_grade_curriculum(row.curriculum.as_ref());
            let grade_layouts = layouts_by_grade
                .get(&row.grade.id)
                .map_or(&[][..], Vec::as_slice);
            let subject_groups = build_subject_groups(
                grade_layouts,
                active_subjects_by_id,
                &active_curriculum_subjects,
                &mut displayed_subject_ids,
            );
            AcademicPublicGradeDto {
                id: row.grade.id,
                name: row.grade.name.clone(),
                level: row.grade.level,
                curriculum_name,
                subject_groups,
            }
        })
        .collect();
    (grades, count_as_i64(displayed_subject_ids.len()))
}

pub(crate) fn build_summary(raw: RawAcademicPublicSummary) -> AcademicPublicSummaryDto {
    let extracurriculars = format_extracurriculars(&raw.extracurriculars);
    let Some(year) = raw.academic_year else {
        return AcademicPublicSummaryDto {
            academic_year: None,
            curricula: Vec::new(),
            primary_curriculum_name: None,
            classroom_count: 0,
            classrooms: Vec::new(),
            subject_count: 0,
            grades: Vec::new(),
            extracurriculars,
        };
    };

    let active_subjects_by_id = build_active_subject_map(&raw.active_subjects);
    let mut sorted_grade_years: Vec<&RawGradeAcademicYear> =
        raw.grade_academic_years.iter().collect();
    sorted_grade_years.sort_by_key(|row| row.grade.level);
    let layouts_by_grade = group_layouts_by_grade(&raw.grade_subject_layouts);
    let curricula = resolve_curricula(&sorted_grade_years, &raw.active_curricula);
    let classrooms = format_classrooms(&raw.classrooms);
    let (grades, subject_count) = build_grades(
        &sorted_grade_years,
        &layouts_by_grade,
        &active_subjects_by_id,
    );

    AcademicPublicSummaryDto {
        academic_year: Some(AcademicPublicYearDto { name: year.name }),
        primary_curriculum_name: curricula.first().cloned(),
        curricula,
        classroom_count: count_as_i64(classrooms.len()),
        classrooms,
        subject_count,
        grades,
        extracurriculars,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::academic_public::dtos::{
        RawActiveAcademicYear, RawCurriculumSubject, RawGradeCurriculum, RawGradeRef,
    };
    use crate::modules::academic_public::subject_groups::DEFAULT_SUBJECT_GROUP_LABEL;

    fn subject(code: Option<&str>, name: &str) -> RawActiveSubject {
        RawActiveSubject {
            id: Uuid::new_v4(),
            code: code.map(str::to_owned),
            name: name.to_owned(),
            is_deleted: false,
        }
    }

    fn cur_subject(sub: &RawActiveSubject) -> RawCurriculumSubject {
        RawCurriculumSubject {
            subject_id: sub.id,
            is_deleted: false,
            subject: sub.clone(),
        }
    }

    fn grade_year(
        id: Uuid,
        name: &str,
        level: i32,
        curriculum: Option<RawGradeCurriculum>,
    ) -> RawGradeAcademicYear {
        RawGradeAcademicYear {
            grade: RawGradeRef {
                id,
                name: name.to_owned(),
                level,
            },
            curriculum,
        }
    }

    fn active_curriculum(name: &str, subjects: &[&RawActiveSubject]) -> RawGradeCurriculum {
        RawGradeCurriculum {
            name: name.to_owned(),
            is_active: true,
            is_deleted: false,
            curriculum_subjects: subjects.iter().map(|sub| cur_subject(sub)).collect(),
        }
    }

    fn layout(
        grade_id: Uuid,
        subject_id: Uuid,
        parent_label: Option<&str>,
        sort_order: i32,
    ) -> RawGradeSubjectLayout {
        RawGradeSubjectLayout {
            grade_id,
            subject_id,
            parent_label: parent_label.map(str::to_owned),
            sort_order,
        }
    }

    fn classroom(code: &str, name: Option<&str>, level: i32, grade: &str) -> RawActiveClassroom {
        RawActiveClassroom {
            code: code.to_owned(),
            name: name.map(str::to_owned),
            grade_level: level,
            grade_name: grade.to_owned(),
        }
    }

    fn cur_name(name: &str) -> RawActiveCurriculum {
        RawActiveCurriculum {
            name: name.to_owned(),
        }
    }

    fn year_2025() -> RawActiveAcademicYear {
        RawActiveAcademicYear {
            name: "2025/2026".to_owned(),
        }
    }

    fn build_grouped_fixture() -> RawAcademicPublicSummary {
        let (g7, g8) = (Uuid::new_v4(), Uuid::new_v4());
        let sub_math = subject(Some("MTK"), "Matematika");
        let sub_fiqih = subject(Some("FQH"), "Fiqih");
        let sub_indo = subject(None, "Bahasa Indonesia");
        let sub_nahwu = subject(Some("NHW"), "Nahwu");
        let sub_stale = subject(Some("STL"), "Mapel Non Kurikulum");
        RawAcademicPublicSummary {
            academic_year: Some(year_2025()),
            active_curricula: vec![cur_name("Kurikulum Merdeka")],
            grade_academic_years: vec![
                grade_year(
                    g8,
                    "Kelas VIII",
                    8,
                    Some(active_curriculum(
                        "Kurikulum Merdeka",
                        &[&sub_math, &sub_nahwu],
                    )),
                ),
                grade_year(
                    g7,
                    "Kelas VII",
                    7,
                    Some(active_curriculum(
                        "Kurikulum Merdeka",
                        &[&sub_math, &sub_fiqih, &sub_indo],
                    )),
                ),
            ],
            grade_subject_layouts: vec![
                layout(g7, sub_stale.id, Some("Peminatan"), 0),
                layout(g7, Uuid::new_v4(), Some("Diniyah"), 1),
                layout(g7, sub_math.id, None, 3),
                layout(g7, sub_fiqih.id, Some("Diniyah"), 2),
                layout(g8, sub_math.id, Some("  "), 1),
                layout(g8, sub_nahwu.id, Some("Diniyah"), 2),
            ],
            active_subjects: vec![sub_math, sub_fiqih, sub_indo, sub_nahwu, sub_stale],
            classrooms: vec![
                classroom("VIII-A", None, 8, "Kelas VIII"),
                classroom("VII-B", Some("Tahfidz"), 7, "Kelas VII"),
                classroom("VII-A", None, 7, "Kelas VII"),
            ],
            extracurriculars: Vec::new(),
        }
    }

    #[test]
    fn without_active_year_returns_empty_academic_fields_and_sorted_extracurriculars() {
        let ext_1 = Uuid::new_v4();
        let ext_2 = Uuid::new_v4();
        let result = build_summary(RawAcademicPublicSummary {
            extracurriculars: vec![
                RawActiveExtracurricular {
                    id: ext_2,
                    name: "Tahfidz".to_owned(),
                    description: Some("Hafalan Al-Quran".to_owned()),
                },
                RawActiveExtracurricular {
                    id: ext_1,
                    name: "Kaligrafi".to_owned(),
                    description: None,
                },
            ],
            ..RawAcademicPublicSummary::default()
        });

        assert_eq!(
            result,
            AcademicPublicSummaryDto {
                academic_year: None,
                curricula: Vec::new(),
                primary_curriculum_name: None,
                classroom_count: 0,
                classrooms: Vec::new(),
                subject_count: 0,
                grades: Vec::new(),
                extracurriculars: vec![
                    AcademicPublicExtracurricularDto {
                        id: ext_1,
                        name: "Kaligrafi".to_owned(),
                        description: None,
                    },
                    AcademicPublicExtracurricularDto {
                        id: ext_2,
                        name: "Tahfidz".to_owned(),
                        description: Some("Hafalan Al-Quran".to_owned()),
                    },
                ],
            }
        );
    }

    #[test]
    fn groups_by_layout_order_applies_default_label_appends_unlaid_out_and_dedups_count() {
        let result = build_summary(build_grouped_fixture());

        assert_eq!(result.classroom_count, 3);
        assert_eq!(
            result.classrooms,
            vec!["VII-A", "VII-B (Tahfidz)", "VIII-A"]
        );
        assert_eq!(result.subject_count, 4);
        assert_eq!(result.grades[0].subject_groups[0].label, "Diniyah");
        assert_eq!(
            result.grades[0].subject_groups[1].label,
            DEFAULT_SUBJECT_GROUP_LABEL
        );
        assert_eq!(
            result.grades[0].subject_groups[1].subjects[0].name,
            "Matematika"
        );
        assert_eq!(
            result.grades[0].subject_groups[1].subjects[1].name,
            "Bahasa Indonesia"
        );
        assert_eq!(
            result.grades[1].subject_groups[0].label,
            DEFAULT_SUBJECT_GROUP_LABEL
        );
        assert_eq!(result.grades[1].subject_groups[1].label, "Diniyah");
    }

    #[test]
    fn grade_without_layouts_groups_all_curriculum_subjects_sorted_under_default_label() {
        let g7 = Uuid::new_v4();
        let sub_1 = subject(Some("AQD"), "Aqidah Akhlak");
        let sub_2 = subject(Some("IPA"), "IPA");
        let result = build_summary(RawAcademicPublicSummary {
            academic_year: Some(year_2025()),
            grade_academic_years: vec![grade_year(
                g7,
                "Kelas VII",
                7,
                Some(active_curriculum("Kurikulum Merdeka", &[&sub_2, &sub_1])),
            )],
            active_subjects: vec![sub_1, sub_2],
            ..RawAcademicPublicSummary::default()
        });

        assert_eq!(result.subject_count, 2);
        assert_eq!(result.grades[0].subject_groups.len(), 1);
        assert_eq!(
            result.grades[0].subject_groups[0].label,
            DEFAULT_SUBJECT_GROUP_LABEL
        );
        assert_eq!(
            result.grades[0].subject_groups[0].subjects[0].name,
            "Aqidah Akhlak"
        );
        assert_eq!(result.grades[0].subject_groups[0].subjects[1].name, "IPA");
    }

    #[test]
    fn falls_back_to_active_curricula_and_keeps_layouts_when_grade_has_no_active_curriculum() {
        let g7 = Uuid::new_v4();
        let sub_1 = subject(Some("MTK"), "Matematika");
        let inactive = RawGradeCurriculum {
            name: "Kurikulum Lama".to_owned(),
            is_active: false,
            is_deleted: false,
            curriculum_subjects: Vec::new(),
        };
        let result = build_summary(RawAcademicPublicSummary {
            academic_year: Some(year_2025()),
            active_curricula: vec![cur_name("Kurikulum Merdeka"), cur_name("Kurikulum Merdeka")],
            grade_academic_years: vec![grade_year(g7, "Kelas VII", 7, Some(inactive))],
            grade_subject_layouts: vec![layout(g7, sub_1.id, None, 1)],
            active_subjects: vec![sub_1],
            ..RawAcademicPublicSummary::default()
        });

        assert_eq!(result.curricula, vec!["Kurikulum Merdeka"]);
        assert_eq!(
            result.primary_curriculum_name.as_deref(),
            Some("Kurikulum Merdeka")
        );
        assert_eq!(result.grades[0].curriculum_name, None);
        assert_eq!(
            result.grades[0].subject_groups[0].label,
            DEFAULT_SUBJECT_GROUP_LABEL
        );
        assert_eq!(result.subject_count, 1);
    }

    #[test]
    fn orders_curricula_by_grade_level_and_preserves_per_grade_curriculum_name() {
        let (g7, g8, g9) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        let sub_1 = subject(Some("MTK"), "Matematika");
        let sub_2 = subject(Some("FQH"), "Fiqih");
        let k13 = active_curriculum("K13 Pesantren", &[&sub_2]);
        let merdeka = active_curriculum("Kurikulum Merdeka", &[&sub_1]);
        let result = build_summary(RawAcademicPublicSummary {
            academic_year: Some(year_2025()),
            active_curricula: vec![cur_name("K13 Pesantren"), cur_name("Kurikulum Merdeka")],
            grade_academic_years: vec![
                grade_year(g8, "Kelas VIII", 8, Some(k13.clone())),
                grade_year(g7, "Kelas VII", 7, Some(merdeka)),
                grade_year(g9, "Kelas IX", 9, Some(k13)),
            ],
            active_subjects: vec![sub_1, sub_2],
            ..RawAcademicPublicSummary::default()
        });

        assert_eq!(result.curricula, vec!["Kurikulum Merdeka", "K13 Pesantren"]);
        assert_eq!(
            result.primary_curriculum_name.as_deref(),
            Some("Kurikulum Merdeka")
        );
        let names: Vec<Option<&str>> = result
            .grades
            .iter()
            .map(|grade| grade.curriculum_name.as_deref())
            .collect();
        assert_eq!(
            names,
            vec![
                Some("Kurikulum Merdeka"),
                Some("K13 Pesantren"),
                Some("K13 Pesantren"),
            ]
        );
        assert_eq!(result.subject_count, 2);
    }
}
