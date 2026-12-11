use std::collections::HashMap;

use jiff::civil::Date;
use platform_core::error::AppError;

use super::{DashboardMonthlyPoint, MonthlyFlowRawRow};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MonthSlot {
    pub year: i32,
    pub month_number: u32,
    pub month: String,
}

#[must_use]
pub fn format_year_month_key(year: i32, month_number: u32) -> String {
    format!("{year:04}-{month_number:02}")
}

#[must_use]
pub fn build_month_window(end_year: i32, end_month: u32, count: i32) -> Vec<MonthSlot> {
    let end_month_i32 = end_month.cast_signed();
    let total_end_months = end_year * 12 + (end_month_i32 - 1);
    let mut slots = Vec::with_capacity(usize::try_from(count.max(0)).unwrap_or(0));
    for offset in (0..count).rev() {
        let index = total_end_months - offset;
        let year = index.div_euclid(12);
        let month_number = u32::try_from(index.rem_euclid(12) + 1).unwrap_or(1);
        slots.push(MonthSlot {
            year,
            month_number,
            month: format_year_month_key(year, month_number),
        });
    }
    slots
}

#[must_use]
pub fn build_year_month_window(year: i32) -> Vec<MonthSlot> {
    build_month_window(year, 12, 12)
}

pub fn month_slot_to_range(slots: &[MonthSlot]) -> Result<(Date, Date), AppError> {
    let first = slots
        .first()
        .ok_or_else(|| AppError::bad_request("Rentang bulan dashboard tidak boleh kosong"))?;
    let last = slots
        .last()
        .ok_or_else(|| AppError::bad_request("Rentang bulan dashboard tidak boleh kosong"))?;
    let first_year = i16::try_from(first.year)
        .map_err(|_| AppError::internal("Tanggal awal bulan dashboard tidak valid"))?;
    let first_month = i8::try_from(first.month_number)
        .map_err(|_| AppError::internal("Tanggal awal bulan dashboard tidak valid"))?;
    let from_date = Date::new(first_year, first_month, 1)
        .map_err(|_| AppError::internal("Tanggal awal bulan dashboard tidak valid"))?;
    let last_year = i16::try_from(last.year)
        .map_err(|_| AppError::internal("Tanggal akhir bulan dashboard tidak valid"))?;
    let last_month = i8::try_from(last.month_number)
        .map_err(|_| AppError::internal("Tanggal akhir bulan dashboard tidak valid"))?;
    let (next_year, next_month) = if last_month == 12 {
        (last_year + 1, 1)
    } else {
        (last_year, last_month + 1)
    };
    let to_exclusive_date = Date::new(next_year, next_month, 1)
        .map_err(|_| AppError::internal("Tanggal akhir bulan dashboard tidak valid"))?;
    Ok((from_date, to_exclusive_date))
}

#[must_use]
pub fn build_monthly_series(
    slots: &[MonthSlot],
    rows: &[MonthlyFlowRawRow],
) -> Vec<DashboardMonthlyPoint> {
    let by_month: HashMap<&str, &MonthlyFlowRawRow> =
        rows.iter().map(|row| (row.month.as_str(), row)).collect();
    slots
        .iter()
        .map(|slot| {
            let (inflow, outflow) = by_month
                .get(slot.month.as_str())
                .map_or((0, 0), |row| (row.inflow, row.outflow));
            DashboardMonthlyPoint {
                month: slot.month.clone(),
                year: slot.year,
                month_number: slot.month_number,
                inflow,
                outflow,
                net: inflow.saturating_sub(outflow),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn builds_rolling_window_across_year_boundary() -> TestResult {
        let slots = build_month_window(2026, 2, 4);
        let keys: Vec<&str> = slots.iter().map(|s| s.month.as_str()).collect();
        assert_eq!(keys, vec!["2025-11", "2025-12", "2026-01", "2026-02"]);
        let (from, to_excl) = month_slot_to_range(&slots)?;
        assert_eq!(from, jiff::civil::date(2025, 11, 1));
        assert_eq!(to_excl, jiff::civil::date(2026, 3, 1));
        Ok(())
    }

    #[test]
    fn builds_full_year_series_with_zero_filled_months() -> TestResult {
        let slots = build_year_month_window(2026);
        assert_eq!(slots.len(), 12);
        let (from, to_excl) = month_slot_to_range(&slots)?;
        assert_eq!(from, jiff::civil::date(2026, 1, 1));
        assert_eq!(to_excl, jiff::civil::date(2027, 1, 1));
        let series = build_monthly_series(
            &slots,
            &[MonthlyFlowRawRow {
                month: "2026-12".to_owned(),
                inflow: 900_000,
                outflow: 350_000,
            }],
        );
        assert_eq!(series[0].inflow, 0);
        assert_eq!(series[11].net, 550_000);
        Ok(())
    }
}
