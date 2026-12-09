use chrono::{DateTime, Datelike, NaiveDate, Utc};
use chrono_tz::Tz;
use platform_core::time::jakarta_date;
use uuid::Uuid;

use crate::platform::academic_lookup::SemesterRef;

pub(super) struct SemesterContext {
    pub selected_semester_id: Option<Uuid>,
    pub active_semester_id: Option<Uuid>,
    pub active_academic_year_label: Option<String>,
    pub selected_academic_year_label: Option<String>,
    pub active_year_semester_ids: Vec<Uuid>,
}

fn clean_label(raw: Option<&str>) -> Option<String> {
    raw.map(str::trim)
        .filter(|v| !v.is_empty())
        .map(str::to_owned)
}

pub(super) fn resolve_semester_context(
    semesters: &[SemesterRef],
    requested_semester_id: Option<Uuid>,
) -> SemesterContext {
    let active = semesters.iter().find(|s| s.is_active);
    let active_semester_id = active.map(|s| s.id);
    let active_academic_year_label =
        active.and_then(|s| clean_label(s.academic_year_name.as_deref()));
    let active_ay_id = active.and_then(|s| s.academic_year_id);

    let active_year_semester_ids = if let Some(act) = active {
        semesters
            .iter()
            .filter(|s| {
                s.id == act.id
                    || (active_ay_id.is_some() && s.academic_year_id == active_ay_id)
                    || (active_academic_year_label.is_some()
                        && clean_label(s.academic_year_name.as_deref())
                            == active_academic_year_label)
            })
            .map(|s| s.id)
            .collect()
    } else {
        Vec::new()
    };

    let selected_semester_id = requested_semester_id.or(active_semester_id);
    let selected_academic_year_label = requested_semester_id
        .and_then(|req_id| semesters.iter().find(|s| s.id == req_id))
        .and_then(|s| clean_label(s.academic_year_name.as_deref()))
        .or_else(|| active_academic_year_label.clone());

    SemesterContext {
        selected_semester_id,
        active_semester_id,
        active_academic_year_label,
        selected_academic_year_label,
        active_year_semester_ids,
    }
}

pub(super) fn jakarta_month_bounds(
    now: DateTime<Utc>,
    tz: Tz,
) -> (NaiveDate, NaiveDate, NaiveDate) {
    let today = jakarta_date(now, tz);
    let month_start = NaiveDate::from_ymd_opt(today.year(), today.month(), 1).unwrap_or(today);
    let next_month_start = if today.month() == 12 {
        NaiveDate::from_ymd_opt(today.year() + 1, 1, 1)
    } else {
        NaiveDate::from_ymd_opt(today.year(), today.month() + 1, 1)
    }
    .unwrap_or(today);
    (month_start, next_month_start, today)
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;
    use chrono_tz::Asia::Jakarta;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn jakarta_month_bounds_respects_utc_midnight_boundary() -> TestResult {
        let before_jakarta_midnight = Utc
            .with_ymd_and_hms(2026, 3, 31, 16, 59, 59)
            .single()
            .ok_or("bad dt")?;
        let (s1, e1, t1) = jakarta_month_bounds(before_jakarta_midnight, Jakarta);
        assert_eq!(t1, NaiveDate::from_ymd_opt(2026, 3, 31).ok_or("d")?);
        assert_eq!(s1, NaiveDate::from_ymd_opt(2026, 3, 1).ok_or("d")?);
        assert_eq!(e1, NaiveDate::from_ymd_opt(2026, 4, 1).ok_or("d")?);

        let after_jakarta_midnight = Utc
            .with_ymd_and_hms(2026, 3, 31, 17, 0, 0)
            .single()
            .ok_or("bad dt")?;
        let (s2, e2, t2) = jakarta_month_bounds(after_jakarta_midnight, Jakarta);
        assert_eq!(t2, NaiveDate::from_ymd_opt(2026, 4, 1).ok_or("d")?);
        assert_eq!(s2, NaiveDate::from_ymd_opt(2026, 4, 1).ok_or("d")?);
        assert_eq!(e2, NaiveDate::from_ymd_opt(2026, 5, 1).ok_or("d")?);

        let new_year_wib = Utc
            .with_ymd_and_hms(2026, 12, 31, 17, 0, 0)
            .single()
            .ok_or("bad dt")?;
        let (s3, e3, t3) = jakarta_month_bounds(new_year_wib, Jakarta);
        assert_eq!(t3, NaiveDate::from_ymd_opt(2027, 1, 1).ok_or("d")?);
        assert_eq!(s3, NaiveDate::from_ymd_opt(2027, 1, 1).ok_or("d")?);
        assert_eq!(e3, NaiveDate::from_ymd_opt(2027, 2, 1).ok_or("d")?);
        Ok(())
    }

    #[test]
    fn resolve_semester_context_handles_empty() {
        let empty = resolve_semester_context(&[], None);
        assert!(empty.selected_semester_id.is_none());
        assert!(empty.active_academic_year_label.is_none());
        assert_eq!(empty.active_year_semester_ids, Vec::<Uuid>::new());
    }

    fn make_sem(
        id: Uuid,
        ay_id: Uuid,
        ay_name: &str,
        type_name: &str,
        is_active: bool,
    ) -> SemesterRef {
        SemesterRef {
            id,
            name: format!("{type_name} {ay_name}"),
            academic_year_id: Some(ay_id),
            academic_year_name: Some(ay_name.to_owned()),
            type_name: Some(type_name.to_owned()),
            is_active,
            start_date: None,
            end_date: None,
        }
    }

    #[test]
    fn resolve_semester_context_collects_active_year() {
        let (ay_26, ay_25) = (Uuid::new_v4(), Uuid::new_v4());
        let (sem_1, sem_2, sem_old) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        let semesters = vec![
            make_sem(sem_1, ay_26, "2026/2027", "Ganjil", true),
            make_sem(sem_2, ay_26, "2026/2027", "Genap", false),
            make_sem(sem_old, ay_25, "2025/2026", "Genap", false),
        ];

        let ctx = resolve_semester_context(&semesters, None);
        assert_eq!(ctx.selected_semester_id, Some(sem_1));
        assert_eq!(ctx.active_academic_year_label.as_deref(), Some("2026/2027"));
        assert_eq!(ctx.active_year_semester_ids, vec![sem_1, sem_2]);

        let filtered = resolve_semester_context(&semesters, Some(sem_old));
        assert_eq!(filtered.selected_semester_id, Some(sem_old));
        assert_eq!(
            filtered.selected_academic_year_label.as_deref(),
            Some("2025/2026")
        );
        assert_eq!(
            filtered.active_academic_year_label.as_deref(),
            Some("2026/2027")
        );
    }
}
