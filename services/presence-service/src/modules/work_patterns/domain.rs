use std::collections::{HashMap, HashSet};

use chrono::NaiveDate;
use platform_core::error::AppError;
use uuid::Uuid;

use crate::shared::date::{parse_hhmm, weekday_sunday_zero};

pub const MIN_PATTERN_NAME_LEN: usize = 2;
pub const MAX_PATTERN_NAME_LEN: usize = 100;
pub const MIN_GRACE_MINUTES: i32 = 0;
pub const MAX_GRACE_MINUTES: i32 = 120;
pub const MAX_HOLIDAY_NAME_LEN: usize = 150;
pub const MIN_HOLIDAY_UPDATE_NAME_LEN: usize = 2;
pub const MAX_BULK_HOLIDAYS: usize = 400;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedPattern {
    pub work_pattern_id: Option<Uuid>,
    pub pattern_name: Option<String>,
    pub is_working_day: bool,
    pub start_time: Option<String>,
    pub end_time: Option<String>,
    pub grace_minutes: i32,
}

impl ResolvedPattern {
    pub fn no_pattern() -> Self {
        Self {
            work_pattern_id: None,
            pattern_name: None,
            is_working_day: true,
            start_time: None,
            end_time: None,
            grace_minutes: 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PatternAssignmentWindow {
    pub work_pattern_id: Uuid,
    pub effective_from: NaiveDate,
    pub effective_to: Option<NaiveDate>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExpansionContext {
    assignments: Vec<PatternAssignmentWindow>,
    pattern_days: HashMap<Uuid, [bool; 7]>,
    default_pattern_days: Option<[bool; 7]>,
    holidays: HashSet<NaiveDate>,
}

impl ExpansionContext {
    pub fn new(
        assignments: Vec<PatternAssignmentWindow>,
        pattern_days: HashMap<Uuid, [bool; 7]>,
        default_pattern_days: Option<[bool; 7]>,
        holidays: HashSet<NaiveDate>,
    ) -> Self {
        Self {
            assignments,
            pattern_days,
            default_pattern_days,
            holidays,
        }
    }

    pub fn resolve_is_working_day(&self, date: NaiveDate) -> bool {
        if self.holidays.contains(&date) {
            return false;
        }
        let weekday_idx = usize::try_from(weekday_sunday_zero(date)).unwrap_or(0);
        if let Some(assigned) = self.assignments.iter().find(|window| {
            window.effective_from <= date && window.effective_to.is_none_or(|to| to >= date)
        }) {
            return self
                .pattern_days
                .get(&assigned.work_pattern_id)
                .and_then(|days| days.get(weekday_idx))
                .copied()
                .unwrap_or(true);
        }
        self.default_pattern_days
            .as_ref()
            .and_then(|days| days.get(weekday_idx))
            .copied()
            .unwrap_or(true)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct ValidatedDayInput {
    pub weekday: i32,
    pub is_working_day: bool,
    pub start_time: String,
    pub end_time: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct ValidatedHolidayInput {
    pub date: NaiveDate,
    pub name: String,
    pub source_calendar_id: Option<Uuid>,
}

pub(super) fn validate_trimmed_len(
    raw: &str,
    min_len: usize,
    max_len: usize,
    code: &str,
    label: &str,
) -> Result<String, AppError> {
    let trimmed = raw.trim();
    let len = trimmed.chars().count();
    if !(min_len..=max_len).contains(&len) {
        return Err(AppError::bad_request_code(
            code,
            format!("{label} harus antara {min_len} hingga {max_len} karakter"),
        ));
    }
    Ok(trimmed.to_owned())
}

pub(super) fn validate_grace_minutes(minutes: i32) -> Result<i32, AppError> {
    if !(MIN_GRACE_MINUTES..=MAX_GRACE_MINUTES).contains(&minutes) {
        return Err(AppError::bad_request_code(
            "INVALID_GRACE_MINUTES",
            format!(
                "Toleransi keterlambatan harus {MIN_GRACE_MINUTES}..={MAX_GRACE_MINUTES} menit"
            ),
        ));
    }
    Ok(minutes)
}

fn validate_single_day(day: &ValidatedDayInput, seen: &mut HashSet<i32>) -> Result<(), AppError> {
    if !(0..=6).contains(&day.weekday) || !seen.insert(day.weekday) {
        return Err(AppError::conflict(
            "INVALID_WEEKDAYS",
            "Setiap weekday 0..=6 harus muncul tepat satu kali",
        ));
    }
    let start_min = parse_hhmm(&day.start_time)?;
    let end_min = parse_hhmm(&day.end_time)?;
    if day.is_working_day && end_min <= start_min {
        return Err(AppError::conflict(
            "INVALID_TIME_RANGE",
            format!(
                "Weekday {}: jam selesai harus lebih besar dari jam mulai",
                day.weekday
            ),
        ));
    }
    Ok(())
}

pub(super) fn validate_pattern_days(
    mut days: Vec<ValidatedDayInput>,
) -> Result<Vec<ValidatedDayInput>, AppError> {
    if days.len() != 7 {
        return Err(AppError::conflict(
            "INVALID_WEEKDAYS",
            "Harus menyertakan tepat 7 hari kerja (0..=6)",
        ));
    }
    let mut seen = HashSet::with_capacity(7);
    for day in &days {
        validate_single_day(day, &mut seen)?;
    }
    days.sort_by_key(|d| d.weekday);
    Ok(days)
}

pub(super) fn deduplicate_holiday_inputs(
    items: Vec<ValidatedHolidayInput>,
) -> Vec<ValidatedHolidayInput> {
    let mut seen = HashSet::with_capacity(items.len());
    items
        .into_iter()
        .filter(|item| seen.insert(item.date))
        .collect()
}

pub(super) fn count_working_days_for_month(
    first: NaiveDate,
    last: NaiveDate,
    working_weekdays: &HashSet<i32>,
    holidays: &HashSet<NaiveDate>,
) -> i32 {
    let mut count = 0;
    let mut cursor = Some(first);
    while let Some(day) = cursor {
        if day > last {
            break;
        }
        let wd = weekday_sunday_zero(day);
        if working_weekdays.contains(&wd) && !holidays.contains(&day) {
            count += 1;
        }
        cursor = day.succ_opt();
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap_or(NaiveDate::MIN)
    }

    fn day(wd: i32, working: bool, start: &str, end: &str) -> ValidatedDayInput {
        ValidatedDayInput {
            weekday: wd,
            is_working_day: working,
            start_time: start.to_owned(),
            end_time: end.to_owned(),
        }
    }

    #[test]
    fn validates_pattern_bounds() {
        assert_eq!(
            validate_trimmed_len(
                "  Piket  ",
                MIN_PATTERN_NAME_LEN,
                MAX_PATTERN_NAME_LEN,
                "INVALID_PATTERN_NAME",
                "Nama pola kerja"
            )
            .ok(),
            Some("Piket".to_owned())
        );
        assert!(
            validate_trimmed_len(
                "A",
                MIN_PATTERN_NAME_LEN,
                MAX_PATTERN_NAME_LEN,
                "INVALID_PATTERN_NAME",
                "Nama pola kerja"
            )
            .is_err()
        );
        assert_eq!(validate_grace_minutes(0).ok(), Some(0));
        assert_eq!(validate_grace_minutes(120).ok(), Some(120));
        assert!(validate_grace_minutes(-1).is_err());
        assert!(validate_grace_minutes(121).is_err());
    }

    #[test]
    fn validates_pattern_days_rules() {
        let valid = vec![
            day(6, false, "00:00", "00:00"),
            day(5, true, "07:00", "14:00"),
            day(4, true, "07:00", "14:00"),
            day(3, true, "07:00", "14:00"),
            day(2, true, "07:00", "14:00"),
            day(1, true, "07:00", "14:00"),
            day(0, false, "00:00", "00:00"),
        ];
        let parsed = validate_pattern_days(valid).ok();
        assert_eq!(parsed.as_ref().map(Vec::len), Some(7));
        assert_eq!(
            parsed.as_ref().and_then(|v| v.first()).map(|x| x.weekday),
            Some(0)
        );
        assert!(validate_pattern_days(vec![day(0, false, "00:00", "00:00")]).is_err());
        assert!(
            validate_pattern_days(vec![
                day(0, false, "00:00", "00:00"),
                day(1, true, "07:00", "07:00"),
                day(2, true, "07:00", "14:00"),
                day(3, true, "07:00", "14:00"),
                day(4, true, "07:00", "14:00"),
                day(5, true, "07:00", "14:00"),
                day(6, false, "00:00", "00:00"),
            ])
            .is_err()
        );
    }

    #[test]
    fn expansion_context_and_month_counting_ignore_weekend_holidays() {
        let p_sat = Uuid::new_v4();
        let mut pattern_days = HashMap::new();
        pattern_days.insert(p_sat, [false, true, true, true, true, true, true]);
        let default_days = Some([false, true, true, true, true, true, false]);
        let assignments = vec![PatternAssignmentWindow {
            work_pattern_id: p_sat,
            effective_from: d(2026, 8, 15),
            effective_to: None,
        }];
        let holidays = HashSet::from([d(2026, 8, 16), d(2026, 8, 17)]);
        let ctx = ExpansionContext::new(assignments, pattern_days, default_days, holidays.clone());

        assert!(!ctx.resolve_is_working_day(d(2026, 8, 8)));
        assert!(ctx.resolve_is_working_day(d(2026, 8, 14)));
        assert!(ctx.resolve_is_working_day(d(2026, 8, 15)));
        assert!(!ctx.resolve_is_working_day(d(2026, 8, 16)));
        assert!(!ctx.resolve_is_working_day(d(2026, 8, 17)));
        assert!(ctx.resolve_is_working_day(d(2026, 8, 18)));

        let working = HashSet::from([1, 2, 3, 4, 5]);
        assert_eq!(
            count_working_days_for_month(d(2026, 8, 1), d(2026, 8, 31), &working, &holidays),
            20
        );
        let sunday_only = HashSet::from([d(2026, 8, 16)]);
        assert_eq!(
            count_working_days_for_month(d(2026, 8, 1), d(2026, 8, 31), &working, &sunday_only),
            21
        );
    }
}
