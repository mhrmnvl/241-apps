use std::collections::{BTreeMap, HashMap, HashSet};

use uuid::Uuid;

use super::dtos::{
    AttendanceRecapDto, AttendanceSuggestedStatus, AttendanceSuggestionItemDto,
    AttendanceSuggestionsDto, AttendanceTrendDto,
};
use crate::platform::presence_lookup::{GateSuggestion, PresenceDayStatus};
use crate::shared::types::AttendanceStatus;

const INDONESIAN_MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "Mei", "Jun", "Jul", "Agu", "Sep", "Okt", "Nov", "Des",
];

#[derive(Debug, Clone, Copy, Default)]
struct StatusBucket {
    present: i64,
    sick: i64,
    excused: i64,
    absent: i64,
    late: i64,
}

impl StatusBucket {
    fn add(&mut self, status: AttendanceStatus, count: i64) {
        match status {
            AttendanceStatus::Present => self.present += count,
            AttendanceStatus::Sick => self.sick += count,
            AttendanceStatus::Excused => self.excused += count,
            AttendanceStatus::Absent => self.absent += count,
            AttendanceStatus::Late => self.late += count,
        }
    }

    fn total(self) -> i64 {
        self.present + self.sick + self.excused + self.absent + self.late
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct RecapCountInput {
    pub enrollment_id: Uuid,
    pub status: AttendanceStatus,
    pub count: i64,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct TrendCountInput {
    pub year: i32,
    pub month: i32,
    pub status: AttendanceStatus,
    pub count: i64,
}

#[expect(
    clippy::cast_precision_loss,
    reason = "attendance counts fit well within exact f64 integer range"
)]
pub(crate) fn calc_attendance_percentage(present: i64, late: i64, total: i64) -> f64 {
    if total <= 0 {
        return 0.0;
    }
    ((((present + late) as f64) / (total as f64)) * 1000.0).round() / 10.0
}

pub(crate) fn class_percentage(rows: &[AttendanceRecapDto]) -> f64 {
    let sum = |count: fn(&AttendanceRecapDto) -> i64| rows.iter().map(count).sum();
    calc_attendance_percentage(
        sum(|row| row.present),
        sum(|row| row.late),
        sum(|row| row.total),
    )
}

pub(crate) fn format_month_label(year: i32, month: i32) -> String {
    let idx = usize::try_from(month.saturating_sub(1)).unwrap_or(0);
    let label = INDONESIAN_MONTHS.get(idx).copied().unwrap_or("Jan");
    format!("{label} {year}")
}

pub(crate) fn build_recap_rows(
    counts: &[RecapCountInput],
    student_names: &HashMap<Uuid, String>,
) -> Vec<AttendanceRecapDto> {
    let mut buckets: BTreeMap<Uuid, StatusBucket> = BTreeMap::new();
    for item in counts {
        buckets
            .entry(item.enrollment_id)
            .or_default()
            .add(item.status, item.count);
    }
    buckets
        .into_iter()
        .map(|(enrollment_id, bucket)| {
            let total = bucket.total();
            let student_name = student_names
                .get(&enrollment_id)
                .cloned()
                .unwrap_or_else(|| "-".to_owned());
            AttendanceRecapDto {
                enrollment_id,
                student_name: Some(student_name),
                present: bucket.present,
                sick: bucket.sick,
                excused: bucket.excused,
                absent: bucket.absent,
                late: bucket.late,
                total,
                percentage: calc_attendance_percentage(bucket.present, bucket.late, total),
            }
        })
        .collect()
}

pub(crate) fn build_trend_points(counts: &[TrendCountInput]) -> Vec<AttendanceTrendDto> {
    let mut buckets: BTreeMap<(i32, i32), StatusBucket> = BTreeMap::new();
    for item in counts {
        buckets
            .entry((item.year, item.month))
            .or_default()
            .add(item.status, item.count);
    }
    buckets
        .into_iter()
        .map(|((year, month), bucket)| {
            let total = bucket.total();
            AttendanceTrendDto {
                year,
                month,
                month_label: format_month_label(year, month),
                present: bucket.present,
                sick: bucket.sick,
                excused: bucket.excused,
                absent: bucket.absent,
                late: bucket.late,
                total,
                percentage: calc_attendance_percentage(bucket.present, bucket.late, total),
            }
        })
        .collect()
}

pub(crate) fn map_gate_suggestions(
    date: String,
    enrolled: &[(Uuid, Uuid)],
    gate: &[GateSuggestion],
) -> AttendanceSuggestionsDto {
    let mut by_user: HashMap<Uuid, Uuid> = HashMap::with_capacity(enrolled.len());
    let mut ordered_enrollment_ids = Vec::with_capacity(enrolled.len());
    for &(user_id, enrollment_id) in enrolled {
        if by_user.insert(user_id, enrollment_id).is_none() {
            ordered_enrollment_ids.push(enrollment_id);
        }
    }
    let mut suggestions = Vec::new();
    let mut scanned = HashSet::new();
    for record in gate {
        let Some(&enrollment_id) = by_user.get(&record.user_id) else {
            continue;
        };
        let suggested_status = match record.status {
            PresenceDayStatus::Present => AttendanceSuggestedStatus::Present,
            PresenceDayStatus::Late => AttendanceSuggestedStatus::Late,
            PresenceDayStatus::Absent
            | PresenceDayStatus::OnLeave
            | PresenceDayStatus::OfficialDuty
            | PresenceDayStatus::NotExpected => continue,
        };
        if scanned.insert(enrollment_id) {
            suggestions.push(AttendanceSuggestionItemDto {
                enrollment_id,
                suggested_status,
                check_in_at: record.check_in_at,
                late_minutes: record.late_minutes,
            });
        }
    }
    let unscanned_enrollment_ids = ordered_enrollment_ids
        .into_iter()
        .filter(|id| !scanned.contains(id))
        .collect();
    AttendanceSuggestionsDto {
        date,
        suggestions,
        unscanned_enrollment_ids,
        available: true,
    }
}

pub(crate) fn degraded_gate_suggestions(
    date: String,
    enrolled: &[(Uuid, Uuid)],
) -> AttendanceSuggestionsDto {
    let mut seen_users = HashSet::with_capacity(enrolled.len());
    let unscanned_enrollment_ids = enrolled
        .iter()
        .filter(|(user_id, _)| seen_users.insert(*user_id))
        .map(|(_, enrollment_id)| *enrollment_id)
        .collect();
    AttendanceSuggestionsDto {
        date,
        suggestions: Vec::new(),
        unscanned_enrollment_ids,
        available: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percentage_and_indonesian_month_labels_match_spec() {
        assert!((calc_attendance_percentage(0, 0, 0) - 0.0).abs() < 1e-9);
        assert!((calc_attendance_percentage(1, 1, 3) - 66.7).abs() < 1e-9);
        assert_eq!(format_month_label(2026, 5), "Mei 2026");
        assert_eq!(format_month_label(2026, 8), "Agu 2026");
        assert_eq!(format_month_label(2026, 10), "Okt 2026");
        assert_eq!(format_month_label(2025, 12), "Des 2025");
    }

    #[test]
    fn gate_suggestions_filter_only_present_and_late() {
        let (u1, u2, u3, e1, e2, e3) = (
            Uuid::new_v4(),
            Uuid::new_v4(),
            Uuid::new_v4(),
            Uuid::new_v4(),
            Uuid::new_v4(),
            Uuid::new_v4(),
        );
        let mapped = map_gate_suggestions(
            "2026-08-10".to_owned(),
            &[(u1, e1), (u2, e2), (u3, e3)],
            &[
                GateSuggestion {
                    user_id: u1,
                    status: PresenceDayStatus::Present,
                    check_in_at: None,
                    late_minutes: 0,
                },
                GateSuggestion {
                    user_id: u2,
                    status: PresenceDayStatus::OnLeave,
                    check_in_at: None,
                    late_minutes: 0,
                },
                GateSuggestion {
                    user_id: u3,
                    status: PresenceDayStatus::Late,
                    check_in_at: None,
                    late_minutes: 5,
                },
            ],
        );
        assert!(mapped.available);
        assert_eq!(mapped.suggestions.len(), 2);
        assert_eq!(mapped.unscanned_enrollment_ids, vec![e2]);
    }
}
