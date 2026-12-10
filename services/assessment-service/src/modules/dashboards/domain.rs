use std::collections::HashMap;

use chrono::{DateTime, Datelike, NaiveDate, NaiveDateTime, NaiveTime, Utc, Weekday};
use chrono_tz::Tz;
use platform_core::time::jakarta_date;
use uuid::Uuid;

use super::dtos::{
    DashboardAttendanceRecapDto, DashboardUngradedAssessmentDto, InstitutionAttendanceTodayDto,
    ScoreCompletenessDto,
};
use crate::platform::academic_lookup::TeachingAssignmentDetail;

pub(crate) const LATEST_SCORE_LIMIT: i64 = 5;
pub(crate) const UNGRADED_ASSESSMENT_LIMIT: usize = 5;
pub(crate) const ENROLLMENT_SCAN_LIMIT: i64 = 2_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct TodayContext {
    pub date: NaiveDate,
    pub is_weekly_holiday: bool,
    pub schedule_day: Option<&'static str>,
}

pub(crate) fn weekday_number(date: NaiveDate) -> i32 {
    match date.weekday() {
        Weekday::Sun => 0,
        Weekday::Mon => 1,
        Weekday::Tue => 2,
        Weekday::Wed => 3,
        Weekday::Thu => 4,
        Weekday::Fri => 5,
        Weekday::Sat => 6,
    }
}

pub(crate) fn schedule_day(date: NaiveDate) -> Option<&'static str> {
    match date.weekday() {
        Weekday::Sun => None,
        Weekday::Mon => Some("MONDAY"),
        Weekday::Tue => Some("TUESDAY"),
        Weekday::Wed => Some("WEDNESDAY"),
        Weekday::Thu => Some("THURSDAY"),
        Weekday::Fri => Some("FRIDAY"),
        Weekday::Sat => Some("SATURDAY"),
    }
}

pub(crate) fn today_context(
    instant: DateTime<Utc>,
    tz: Tz,
    weekly_holidays: &[i32],
) -> TodayContext {
    let date = jakarta_date(instant, tz);
    let weekday = weekday_number(date);
    TodayContext {
        date,
        is_weekly_holiday: weekly_holidays.contains(&weekday),
        schedule_day: schedule_day(date),
    }
}

pub(crate) fn jakarta_midnight_utc(date: NaiveDate) -> DateTime<Utc> {
    DateTime::from_naive_utc_and_offset(NaiveDateTime::new(date, NaiveTime::MIN), Utc)
}

pub(crate) fn attendance_recap_from_counts(rows: &[(String, i64)]) -> DashboardAttendanceRecapDto {
    let mut recap = DashboardAttendanceRecapDto::default();
    for (status, count) in rows {
        match status.as_str() {
            "PRESENT" => recap.present = *count,
            "ABSENT" => recap.absent = *count,
            "LATE" => recap.late = *count,
            "EXCUSED" => recap.excused = *count,
            "SICK" => recap.sick = *count,
            _ => {}
        }
    }
    recap
}

pub(crate) fn institution_attendance_from_counts(
    date: NaiveDate,
    rows: &[(String, i64)],
) -> InstitutionAttendanceTodayDto {
    let mut present = 0_i64;
    let mut sick = 0_i64;
    let mut permit = 0_i64;
    let mut absent = 0_i64;
    for (status, count) in rows {
        match status.as_str() {
            "PRESENT" | "LATE" => present += *count,
            "SICK" => sick = *count,
            "EXCUSED" => permit = *count,
            "ABSENT" => absent = *count,
            _ => {}
        }
    }
    InstitutionAttendanceTodayDto {
        present,
        sick,
        permit,
        absent,
        date: jakarta_midnight_utc(date),
    }
}

pub(crate) fn filter_ungraded_assessments(
    items: Vec<DashboardUngradedAssessmentDto>,
) -> (Vec<DashboardUngradedAssessmentDto>, i64) {
    let mut outstanding: Vec<_> = items
        .into_iter()
        .filter(|row| row.student_count > 0 && row.graded_count < row.student_count)
        .collect();
    let total = i64::try_from(outstanding.len()).unwrap_or(i64::MAX);
    outstanding.truncate(UNGRADED_ASSESSMENT_LIMIT);
    (outstanding, total)
}

pub(crate) fn group_classroom_item_counts(
    items: &[(Uuid, i64)],
    assignments: &[TeachingAssignmentDetail],
    semester_id: Uuid,
) -> HashMap<Uuid, (i64, i64)> {
    let classroom_of: HashMap<Uuid, Uuid> = assignments
        .iter()
        .filter(|a| a.semester_id == semester_id)
        .map(|a| (a.id, a.classroom_id))
        .collect();
    let mut grouped: HashMap<Uuid, (i64, i64)> = HashMap::new();
    for &(ta_id, filled) in items {
        if let Some(&classroom_id) = classroom_of.get(&ta_id) {
            let entry = grouped.entry(classroom_id).or_insert((0, 0));
            entry.0 += 1;
            entry.1 += filled;
        }
    }
    grouped
}

pub(crate) fn build_score_completeness(
    grouped: &HashMap<Uuid, (i64, i64)>,
    student_counts: &HashMap<Uuid, i64>,
    classroom_names: &HashMap<Uuid, String>,
) -> Vec<ScoreCompletenessDto> {
    let mut rows: Vec<_> = grouped
        .iter()
        .map(|(&classroom_id, &(item_count, filled))| {
            let student_count = student_counts.get(&classroom_id).copied().unwrap_or(0);
            let classroom_name = classroom_names
                .get(&classroom_id)
                .cloned()
                .unwrap_or_default();
            ScoreCompletenessDto {
                classroom_id,
                classroom_name,
                filled,
                expected: item_count * student_count,
            }
        })
        .collect();
    rows.sort_by(|a, b| {
        a.classroom_name
            .to_lowercase()
            .cmp(&b.classroom_name.to_lowercase())
            .then_with(|| a.classroom_name.cmp(&b.classroom_name))
            .then_with(|| a.classroom_id.cmp(&b.classroom_id))
    });
    rows
}

#[cfg(test)]
mod tests {
    use chrono_tz::Asia::Jakarta;

    use super::*;

    fn parse_utc(raw: &str) -> Result<DateTime<Utc>, chrono::ParseError> {
        Ok(DateTime::parse_from_rfc3339(raw)?.with_timezone(&Utc))
    }

    #[test]
    fn today_context_respects_jakarta_utc_midnight_boundary() -> Result<(), chrono::ParseError> {
        let before = parse_utc("2026-11-05T16:59:59Z")?;
        let ctx_before = today_context(before, Jakarta, &[5]);
        assert_eq!(ctx_before.date.to_string(), "2026-11-05");
        assert!(!ctx_before.is_weekly_holiday);
        assert_eq!(ctx_before.schedule_day, Some("THURSDAY"));

        let at_midnight = parse_utc("2026-11-05T17:00:00Z")?;
        let ctx_after = today_context(at_midnight, Jakarta, &[5]);
        assert_eq!(ctx_after.date.to_string(), "2026-11-06");
        assert!(ctx_after.is_weekly_holiday);
        assert_eq!(ctx_after.schedule_day, Some("FRIDAY"));

        let sunday_wib = parse_utc("2026-11-07T17:30:00Z")?;
        let ctx_sun = today_context(sunday_wib, Jakarta, &[0]);
        assert_eq!(ctx_sun.date.to_string(), "2026-11-08");
        assert!(ctx_sun.is_weekly_holiday);
        assert_eq!(ctx_sun.schedule_day, None);
        Ok(())
    }

    #[test]
    fn institution_attendance_combines_present_and_late_and_maps_permit() {
        let date = NaiveDate::from_ymd_opt(2026, 11, 6).unwrap_or(NaiveDate::MIN);
        let rows = vec![
            ("PRESENT".to_owned(), 10),
            ("LATE".to_owned(), 3),
            ("SICK".to_owned(), 2),
            ("EXCUSED".to_owned(), 4),
            ("ABSENT".to_owned(), 1),
        ];
        let dto = institution_attendance_from_counts(date, &rows);
        assert_eq!(dto.present, 13);
        assert_eq!(dto.sick, 2);
        assert_eq!(dto.permit, 4);
        assert_eq!(dto.absent, 1);
        assert_eq!(dto.date.to_rfc3339(), "2026-11-06T00:00:00+00:00");
    }

    #[test]
    fn filter_ungraded_caps_at_five_and_preserves_total() {
        let mut items = Vec::new();
        for i in 0..7 {
            items.push(DashboardUngradedAssessmentDto {
                id: Uuid::new_v4(),
                name: format!("UH {i}"),
                subject_name: "MTK".to_owned(),
                classroom_code: "7A".to_owned(),
                graded_count: 1,
                student_count: 5,
            });
        }
        items.push(DashboardUngradedAssessmentDto {
            id: Uuid::new_v4(),
            name: "Full".to_owned(),
            subject_name: "MTK".to_owned(),
            classroom_code: "7A".to_owned(),
            graded_count: 5,
            student_count: 5,
        });
        items.push(DashboardUngradedAssessmentDto {
            id: Uuid::new_v4(),
            name: "Empty".to_owned(),
            subject_name: "MTK".to_owned(),
            classroom_code: "7Z".to_owned(),
            graded_count: 0,
            student_count: 0,
        });
        let (rows, total) = filter_ungraded_assessments(items);
        assert_eq!(rows.len(), 5);
        assert_eq!(total, 7);
    }

    fn make_ta(id: Uuid, classroom_id: Uuid, semester_id: Uuid) -> TeachingAssignmentDetail {
        TeachingAssignmentDetail {
            id,
            employee_id: Uuid::new_v4(),
            classroom_id,
            subject_id: Uuid::new_v4(),
            semester_id,
            subject_code: None,
            subject_name: "MTK".to_owned(),
            classroom_code: "X".to_owned(),
            classroom_name: None,
            classroom_grade_id: Uuid::new_v4(),
            classroom_academic_year_id: Uuid::new_v4(),
            passing_score: None,
            employee_user_id: None,
        }
    }

    #[test]
    fn score_completeness_filters_active_semester_and_sorts_by_name() {
        let (sem, other_sem, cls_b, cls_a, cls_old) = (
            Uuid::new_v4(),
            Uuid::new_v4(),
            Uuid::new_v4(),
            Uuid::new_v4(),
            Uuid::new_v4(),
        );
        let (ta_b1, ta_b2, ta_a, ta_old) = (
            Uuid::new_v4(),
            Uuid::new_v4(),
            Uuid::new_v4(),
            Uuid::new_v4(),
        );
        let assignments = vec![
            make_ta(ta_b1, cls_b, sem),
            make_ta(ta_b2, cls_b, sem),
            make_ta(ta_a, cls_a, sem),
            make_ta(ta_old, cls_old, other_sem),
        ];
        let items = vec![(ta_b1, 10), (ta_b2, 5), (ta_a, 0), (ta_old, 9)];
        let grouped = group_classroom_item_counts(&items, &assignments, sem);
        let counts = HashMap::from([(cls_b, 10), (cls_a, 4)]);
        let names = HashMap::from([(cls_b, "7B".to_owned()), (cls_a, "7A".to_owned())]);
        let rows = build_score_completeness(&grouped, &counts, &names);
        assert_eq!(
            rows,
            vec![
                ScoreCompletenessDto {
                    classroom_id: cls_a,
                    classroom_name: "7A".to_owned(),
                    filled: 0,
                    expected: 4,
                },
                ScoreCompletenessDto {
                    classroom_id: cls_b,
                    classroom_name: "7B".to_owned(),
                    filled: 15,
                    expected: 20,
                },
            ]
        );
    }
}
