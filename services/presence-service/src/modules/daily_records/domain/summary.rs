use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::models::PresenceDayStatus;
use crate::modules::attendance_periods::AttendancePeriodStatus;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DailySummaryRow {
    pub user_id: Uuid,
    pub status: PresenceDayStatus,
    pub late_minutes: i32,
    pub early_leave_minutes: i32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MonthlySummaryTotals {
    pub user_id: Uuid,
    pub present_days: i32,
    pub absent_days: i32,
    pub late_count: i32,
    pub late_minutes: i32,
    pub early_leave_count: i32,
    pub leave_days: i32,
    pub official_duty_days: i32,
}

impl MonthlySummaryTotals {
    pub fn zero(user_id: Uuid) -> Self {
        Self {
            user_id,
            present_days: 0,
            absent_days: 0,
            late_count: 0,
            late_minutes: 0,
            early_leave_count: 0,
            leave_days: 0,
            official_duty_days: 0,
        }
    }

    fn apply_row(&mut self, row: &DailySummaryRow) {
        match row.status {
            PresenceDayStatus::Present => self.present_days += 1,
            PresenceDayStatus::Late => {
                self.present_days += 1;
                self.late_count += 1;
            }
            PresenceDayStatus::Absent => self.absent_days += 1,
            PresenceDayStatus::OnLeave => self.leave_days += 1,
            PresenceDayStatus::OfficialDuty => self.official_duty_days += 1,
            PresenceDayStatus::NotExpected => {}
        }
        if row.early_leave_minutes > 0 {
            self.early_leave_count += 1;
        }
        self.late_minutes += row.late_minutes.max(0);
    }
}

pub fn deduplicate_preserve_order(user_ids: &[Uuid]) -> Vec<Uuid> {
    let mut seen = HashSet::with_capacity(user_ids.len());
    user_ids
        .iter()
        .copied()
        .filter(|id| seen.insert(*id))
        .collect()
}

pub fn summarize_daily_rows(
    user_ids: &[Uuid],
    rows: &[DailySummaryRow],
) -> Vec<MonthlySummaryTotals> {
    let ordered_ids = deduplicate_preserve_order(user_ids);
    let mut index_by_user: HashMap<Uuid, usize> = HashMap::with_capacity(ordered_ids.len());
    let mut totals: Vec<MonthlySummaryTotals> = ordered_ids
        .iter()
        .enumerate()
        .map(|(idx, &uid)| {
            index_by_user.insert(uid, idx);
            MonthlySummaryTotals::zero(uid)
        })
        .collect();

    for row in rows {
        if let Some(&idx) = index_by_user.get(&row.user_id)
            && let Some(target) = totals.get_mut(idx)
        {
            target.apply_row(row);
        }
    }
    totals
}

pub fn compute_attendance_rate(present_days: i32, absent_days: i32) -> f64 {
    let denom = present_days + absent_days;
    if denom <= 0 {
        0.0
    } else {
        ((f64::from(present_days) / f64::from(denom)) * 1000.0).round() / 10.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct MonthlyPresenceSummaryDto {
    pub user_id: Uuid,
    pub present_days: i32,
    pub absent_days: i32,
    pub late_count: i32,
    pub late_minutes: i32,
    pub early_leave_count: i32,
    pub leave_days: i32,
    pub official_duty_days: i32,
}

impl From<MonthlySummaryTotals> for MonthlyPresenceSummaryDto {
    fn from(t: MonthlySummaryTotals) -> Self {
        Self {
            user_id: t.user_id,
            present_days: t.present_days,
            absent_days: t.absent_days,
            late_count: t.late_count,
            late_minutes: t.late_minutes,
            early_leave_count: t.early_leave_count,
            leave_days: t.leave_days,
            official_duty_days: t.official_duty_days,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct RecapPeriodDto {
    pub year: i32,
    pub month: i32,
    pub status: AttendancePeriodStatus,
    pub working_days: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PresenceRecapRowDto {
    pub user_id: Uuid,
    pub display_name: Option<String>,
    pub present_days: i32,
    pub absent_days: i32,
    pub late_count: i32,
    pub late_minutes: i32,
    pub early_leave_count: i32,
    pub leave_days: i32,
    pub official_duty_days: i32,
    pub attendance_rate: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PresenceRecapDto {
    pub period: RecapPeriodDto,
    pub rows: Vec<PresenceRecapRowDto>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct PresenceRecapExportRowDto {
    #[serde(rename = "Nama")]
    pub nama: String,
    #[serde(rename = "Hadir")]
    pub hadir: i32,
    #[serde(rename = "Alpa")]
    pub alpa: i32,
    #[serde(rename = "Terlambat")]
    pub terlambat: i32,
    #[serde(rename = "Menit Terlambat")]
    pub menit_terlambat: i32,
    #[serde(rename = "Pulang Cepat")]
    pub pulang_cepat: i32,
    #[serde(rename = "Izin")]
    pub izin: i32,
    #[serde(rename = "Dinas Luar")]
    pub dinas_luar: i32,
    #[serde(rename = "Persentase Kehadiran")]
    pub persentase_kehadiran: f64,
}

impl From<PresenceRecapRowDto> for PresenceRecapExportRowDto {
    fn from(row: PresenceRecapRowDto) -> Self {
        let nama = row
            .display_name
            .as_deref()
            .filter(|name| !name.is_empty())
            .unwrap_or("—")
            .to_owned();
        Self {
            nama,
            hadir: row.present_days,
            alpa: row.absent_days,
            terlambat: row.late_count,
            menit_terlambat: row.late_minutes,
            pulang_cepat: row.early_leave_count,
            izin: row.leave_days,
            dinas_luar: row.official_duty_days,
            persentase_kehadiran: row.attendance_rate,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(user_id: Uuid, status: PresenceDayStatus, late: i32, early: i32) -> DailySummaryRow {
        DailySummaryRow {
            user_id,
            status,
            late_minutes: late,
            early_leave_minutes: early,
        }
    }

    #[test]
    fn summarizes_daily_rows_deduplicating_and_preserving_order() {
        let u1 = Uuid::new_v4();
        let u2 = Uuid::new_v4();
        let u_extra = Uuid::new_v4();
        let rows = vec![
            row(u1, PresenceDayStatus::Present, 0, 0),
            row(u1, PresenceDayStatus::Late, 12, 5),
            row(u1, PresenceDayStatus::Absent, 0, 0),
            row(u1, PresenceDayStatus::OnLeave, 0, 0),
            row(u1, PresenceDayStatus::OfficialDuty, 0, 0),
            row(u1, PresenceDayStatus::NotExpected, -3, 0),
            row(u_extra, PresenceDayStatus::Present, 0, 0),
        ];
        let out = summarize_daily_rows(&[u2, u1, u2], &rows);
        assert_eq!(
            out,
            vec![
                MonthlySummaryTotals::zero(u2),
                MonthlySummaryTotals {
                    user_id: u1,
                    present_days: 2,
                    absent_days: 1,
                    late_count: 1,
                    late_minutes: 12,
                    early_leave_count: 1,
                    leave_days: 1,
                    official_duty_days: 1,
                },
            ]
        );
    }

    #[test]
    fn rounds_attendance_rate_correctly() {
        assert!((compute_attendance_rate(0, 0) - 0.0).abs() < f64::EPSILON);
        assert!((compute_attendance_rate(21, 1) - 95.5).abs() < f64::EPSILON);
        assert!((compute_attendance_rate(19, 1) - 95.0).abs() < f64::EPSILON);
    }
}
