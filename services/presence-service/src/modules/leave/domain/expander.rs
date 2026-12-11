use std::collections::HashSet;

use jiff::civil::Date;

use crate::modules::work_patterns::ExpansionContext;

pub fn expand_working_days(ctx: &ExpansionContext, start: Date, end: Date) -> Vec<Date> {
    let mut days = Vec::new();
    let mut cursor = Some(start);
    while let Some(day) = cursor {
        if day > end {
            break;
        }
        if ctx.resolve_is_working_day(day) {
            days.push(day);
        }
        cursor = day.tomorrow().ok();
    }
    days
}

pub fn distinct_year_months(days: &[Date]) -> Vec<(i32, i32)> {
    let mut seen = HashSet::new();
    let mut months = Vec::new();
    for &day in days {
        let pair = (i32::from(day.year()), i32::from(day.month()));
        if seen.insert(pair) {
            months.push(pair);
        }
    }
    months
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use uuid::Uuid;

    use super::*;
    use crate::modules::work_patterns::PatternAssignmentWindow;

    fn d(y: i16, m: i8, day: i8) -> Date {
        jiff::civil::date(y, m, day)
    }

    #[test]
    fn expands_working_days_with_pattern_switch_and_holidays() {
        let p_sat = Uuid::new_v4();
        let mut pattern_days = HashMap::new();
        pattern_days.insert(p_sat, [false, true, true, true, true, true, true]);
        let default_days = Some([false, true, true, true, true, true, false]);
        let assignments = vec![PatternAssignmentWindow {
            work_pattern_id: p_sat,
            effective_from: d(2026, 8, 15),
            effective_to: None,
        }];
        let holidays = HashSet::from([d(2026, 8, 17)]);
        let ctx = ExpansionContext::new(assignments, pattern_days, default_days, holidays);

        let expanded = expand_working_days(&ctx, d(2026, 8, 13), d(2026, 8, 18));
        assert_eq!(
            expanded,
            vec![
                d(2026, 8, 13),
                d(2026, 8, 14),
                d(2026, 8, 15),
                d(2026, 8, 18)
            ]
        );
        assert_eq!(
            expand_working_days(&ctx, d(2026, 8, 16), d(2026, 8, 17)),
            Vec::<Date>::new()
        );
    }

    #[test]
    fn collects_distinct_year_months_across_boundaries() {
        let days = vec![
            d(2026, 12, 30),
            d(2026, 12, 31),
            d(2027, 1, 1),
            d(2027, 1, 4),
        ];
        assert_eq!(distinct_year_months(&days), vec![(2026, 12), (2027, 1)]);
    }
}
