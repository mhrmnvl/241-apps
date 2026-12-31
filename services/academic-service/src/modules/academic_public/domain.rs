use std::collections::HashSet;

use super::dto::{
    AcademicPublicExtracurricularDto, AcademicPublicGradeDto, AcademicPublicSummaryDto,
    AcademicPublicYearDto, RawAcademicPublicSummary, RawActiveClassroom, RawActiveCurriculum,
    RawActiveExtracurricular, RawGradeAcademicYear,
};
use super::subject_groups::{active_curriculum, build_subject_groups, cmp_name};
use crate::shared::classroom_display::classroom_display_name;
use crate::shared::subject_order::SubjectPlaceRow;

fn count_as_i64(len: usize) -> i64 {
    i64::try_from(len).unwrap_or(i64::MAX)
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

pub(crate) fn classroom_label(code: &str, name: Option<&str>, grade_name: &str) -> String {
    let display = classroom_display_name(Some(code), name, Some(grade_name));
    if display.is_empty() {
        code.to_owned()
    } else {
        display
    }
}

fn format_classrooms(classrooms: &[RawActiveClassroom]) -> Vec<String> {
    let mut items: Vec<(i32, String)> = classrooms
        .iter()
        .map(|classroom| {
            let label = classroom_label(
                &classroom.code,
                classroom.name.as_deref(),
                &classroom.grade_name,
            );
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
            schedules: item.schedules.clone(),
        })
        .collect()
}

fn build_grades(
    sorted_grade_years: &[&RawGradeAcademicYear],
    places: &[SubjectPlaceRow],
) -> (Vec<AcademicPublicGradeDto>, i64) {
    let mut displayed_subject_ids = HashSet::new();
    let grades = sorted_grade_years
        .iter()
        .map(|row| {
            let curriculum = active_curriculum(row.curriculum.as_ref());
            AcademicPublicGradeDto {
                id: row.grade.id,
                name: row.grade.name.clone(),
                level: row.grade.level,
                curriculum_name: curriculum.map(|curriculum| curriculum.name.clone()),
                subject_groups: build_subject_groups(
                    places,
                    curriculum,
                    &mut displayed_subject_ids,
                ),
            }
        })
        .collect();
    (grades, count_as_i64(displayed_subject_ids.len()))
}

pub(crate) fn build_summary(raw: RawAcademicPublicSummary) -> AcademicPublicSummaryDto {
    let extracurriculars = format_extracurriculars(&raw.extracurriculars);
    let Some(year) = raw.academic_year else {
        return AcademicPublicSummaryDto {
            extracurriculars,
            ..AcademicPublicSummaryDto::default()
        };
    };

    let mut sorted_grade_years: Vec<&RawGradeAcademicYear> =
        raw.grade_academic_years.iter().collect();
    sorted_grade_years.sort_by_key(|row| row.grade.level);
    let curricula = resolve_curricula(&sorted_grade_years, &raw.active_curricula);
    let classrooms = format_classrooms(&raw.classrooms);
    let (grades, subject_count) = build_grades(&sorted_grade_years, &raw.subject_places);

    AcademicPublicSummaryDto {
        academic_year: Some(AcademicPublicYearDto { name: year.name }),
        primary_curriculum_name: curricula.first().cloned(),
        curricula,
        classroom_count: count_as_i64(classrooms.len()),
        classrooms,
        subject_count,
        grades,
        extracurriculars,
        ..AcademicPublicSummaryDto::default()
    }
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;
    use crate::modules::academic_public::dto::{
        RawActiveAcademicYear, RawGradeCurriculum, RawGradeRef,
    };

    fn placed(
        position: i32,
        group: Option<&str>,
        code: Option<&str>,
        name: &str,
    ) -> SubjectPlaceRow {
        SubjectPlaceRow {
            subject_id: Uuid::new_v4(),
            code: code.map(str::to_owned),
            name: name.to_owned(),
            group_name: group.map(str::to_owned),
            position,
            is_deleted: false,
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

    fn curriculum_of(name: &str, subjects: &[&SubjectPlaceRow]) -> RawGradeCurriculum {
        RawGradeCurriculum {
            name: name.to_owned(),
            is_active: true,
            is_deleted: false,
            subject_ids: subjects.iter().map(|subject| subject.subject_id).collect(),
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
        let sub_fiqh = placed(1, Some("Diniyah"), Some("FQH"), "Fiqih");
        let sub_grammar = placed(2, Some("Diniyah"), Some("NHW"), "Nahwu");
        let sub_math = placed(3, None, Some("MTK"), "Matematika");
        let sub_stale = placed(4, Some("Peminatan"), Some("STL"), "Mapel Non Kurikulum");
        let sub_indonesian = placed(5, None, None, "Bahasa Indonesia");
        let mut sub_deleted = placed(6, None, None, "Mapel Dihapus");
        sub_deleted.is_deleted = true;
        RawAcademicPublicSummary {
            academic_year: Some(year_2025()),
            active_curricula: vec![cur_name("Kurikulum Merdeka")],
            grade_academic_years: vec![
                grade_year(
                    g8,
                    "Kelas VIII",
                    8,
                    Some(curriculum_of(
                        "Kurikulum Merdeka",
                        &[&sub_math, &sub_grammar],
                    )),
                ),
                grade_year(
                    g7,
                    "Kelas VII",
                    7,
                    Some(curriculum_of(
                        "Kurikulum Merdeka",
                        &[&sub_math, &sub_fiqh, &sub_indonesian, &sub_deleted],
                    )),
                ),
            ],
            subject_places: vec![
                sub_fiqh,
                sub_grammar,
                sub_math,
                sub_stale,
                sub_indonesian,
                sub_deleted,
            ],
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
                    schedules: Vec::new(),
                },
                RawActiveExtracurricular {
                    id: ext_1,
                    name: "Kaligrafi".to_owned(),
                    description: None,
                    schedules: Vec::new(),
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
                        schedules: Vec::new(),
                    },
                    AcademicPublicExtracurricularDto {
                        id: ext_2,
                        name: "Tahfidz".to_owned(),
                        description: Some("Hafalan Al-Quran".to_owned()),
                        schedules: Vec::new(),
                    },
                ],
                ..AcademicPublicSummaryDto::default()
            }
        );
    }

    #[test]
    fn groups_follow_the_one_order_and_hold_only_subjects_of_the_curriculum() {
        let result = build_summary(build_grouped_fixture());

        assert_eq!(result.classroom_count, 3);
        assert_eq!(
            result.classrooms,
            vec!["VII-A", "VII-B (Tahfidz)", "VIII-A"]
        );
        assert_eq!(result.subject_count, 4);
        assert_eq!(
            result.grades[0].subject_groups[0].label.as_deref(),
            Some("Diniyah")
        );
        assert_eq!(result.grades[0].subject_groups[1].label, None);
        assert_eq!(
            result.grades[0].subject_groups[1].subjects[0].name,
            "Matematika"
        );
        assert_eq!(
            result.grades[0].subject_groups[1].subjects[1].name,
            "Bahasa Indonesia"
        );
        assert_eq!(
            result.grades[1].subject_groups[0].label.as_deref(),
            Some("Diniyah")
        );
        assert_eq!(result.grades[1].subject_groups[1].label, None);
    }

    #[test]
    fn subjects_without_a_group_share_one_group_without_a_name() {
        let g7 = Uuid::new_v4();
        let sub_1 = placed(1, None, Some("AQD"), "Aqidah Akhlak");
        let sub_2 = placed(2, None, Some("IPA"), "IPA");
        let result = build_summary(RawAcademicPublicSummary {
            academic_year: Some(year_2025()),
            grade_academic_years: vec![grade_year(
                g7,
                "Kelas VII",
                7,
                Some(curriculum_of("Kurikulum Merdeka", &[&sub_2, &sub_1])),
            )],
            subject_places: vec![sub_1, sub_2],
            ..RawAcademicPublicSummary::default()
        });

        assert_eq!(result.subject_count, 2);
        assert_eq!(result.grades[0].subject_groups.len(), 1);
        assert_eq!(result.grades[0].subject_groups[0].label, None);
        assert_eq!(
            result.grades[0].subject_groups[0].subjects[0].name,
            "Aqidah Akhlak"
        );
        assert_eq!(result.grades[0].subject_groups[0].subjects[1].name, "IPA");
    }

    #[test]
    fn a_grade_without_an_active_curriculum_has_no_subjects() {
        let g7 = Uuid::new_v4();
        let sub_1 = placed(1, None, Some("MTK"), "Matematika");
        let inactive = RawGradeCurriculum {
            name: "Kurikulum Lama".to_owned(),
            is_active: false,
            is_deleted: false,
            subject_ids: HashSet::from([sub_1.subject_id]),
        };
        let result = build_summary(RawAcademicPublicSummary {
            academic_year: Some(year_2025()),
            active_curricula: vec![cur_name("Kurikulum Merdeka"), cur_name("Kurikulum Merdeka")],
            grade_academic_years: vec![grade_year(g7, "Kelas VII", 7, Some(inactive))],
            subject_places: vec![sub_1],
            ..RawAcademicPublicSummary::default()
        });

        assert_eq!(result.curricula, vec!["Kurikulum Merdeka"]);
        assert_eq!(
            result.primary_curriculum_name.as_deref(),
            Some("Kurikulum Merdeka")
        );
        assert_eq!(result.grades[0].curriculum_name, None);
        assert_eq!(result.grades[0].subject_groups, Vec::new());
        assert_eq!(result.subject_count, 0);
    }

    #[test]
    fn orders_curricula_by_grade_level_and_preserves_per_grade_curriculum_name() {
        let (g7, g8, g9) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        let sub_1 = placed(1, None, Some("MTK"), "Matematika");
        let sub_2 = placed(2, None, Some("FQH"), "Fiqih");
        let k13 = curriculum_of("K13 Pesantren", &[&sub_2]);
        let merdeka = curriculum_of("Kurikulum Merdeka", &[&sub_1]);
        let result = build_summary(RawAcademicPublicSummary {
            academic_year: Some(year_2025()),
            active_curricula: vec![cur_name("K13 Pesantren"), cur_name("Kurikulum Merdeka")],
            grade_academic_years: vec![
                grade_year(g8, "Kelas VIII", 8, Some(k13.clone())),
                grade_year(g7, "Kelas VII", 7, Some(merdeka)),
                grade_year(g9, "Kelas IX", 9, Some(k13)),
            ],
            subject_places: vec![sub_1, sub_2],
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
