use chrono::{DateTime, NaiveDate, Utc};
use platform_core::error::AppError;
use uuid::Uuid;

use crate::shared::enums::AdmissionStatus;

pub const MOVABLE_STATUSES: [AdmissionStatus; 4] = [
    AdmissionStatus::Draft,
    AdmissionStatus::Submitted,
    AdmissionStatus::RevisionNeeded,
    AdmissionStatus::Verified,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WaveCapacity {
    pub quota: i32,
    pub filled_count: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TargetWaveCandidate {
    pub id: Uuid,
    pub academic_year_id: Uuid,
    pub start_date: NaiveDate,
    pub quota: i32,
    pub filled_count: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WaveRow {
    pub id: Uuid,
    pub name: String,
    pub code: String,
    pub academic_year_id: Uuid,
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub quota: i32,
    pub registration_fee: i64,
    pub description: Option<String>,
    pub is_active: bool,
    pub last_registration_seq: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub fn is_wave_full(wave: &WaveCapacity) -> bool {
    wave.filled_count >= i64::from(wave.quota)
}

pub fn pick_target_wave(
    source_id: Uuid,
    source_academic_year_id: Uuid,
    source_start_date: NaiveDate,
    candidates: &[TargetWaveCandidate],
) -> Option<&TargetWaveCandidate> {
    candidates
        .iter()
        .filter(|candidate| {
            candidate.id != source_id
                && candidate.academic_year_id == source_academic_year_id
                && candidate.start_date > source_start_date
                && !is_wave_full(&WaveCapacity {
                    quota: candidate.quota,
                    filled_count: candidate.filled_count,
                })
        })
        .min_by_key(|candidate| (candidate.start_date, candidate.id))
}

pub(super) fn validate_wave_dates(
    start_date: NaiveDate,
    end_date: NaiveDate,
) -> Result<(), AppError> {
    if end_date <= start_date {
        return Err(AppError::bad_request("End date must be after start date"));
    }
    Ok(())
}

pub(super) fn validate_wave_numbers(quota: i32, registration_fee: i64) -> Result<(), AppError> {
    if quota < 1 {
        return Err(AppError::bad_request("Kuota minimal 1"));
    }
    if registration_fee < 0 {
        return Err(AppError::bad_request(
            "Biaya pendaftaran tidak boleh negatif",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    fn cand(
        id: Uuid,
        ay: Uuid,
        start_date: NaiveDate,
        quota: i32,
        filled_count: i64,
    ) -> TargetWaveCandidate {
        TargetWaveCandidate {
            id,
            academic_year_id: ay,
            start_date,
            quota,
            filled_count,
        }
    }

    #[test]
    fn checks_wave_capacity_boundary() {
        assert!(!is_wave_full(&WaveCapacity {
            quota: 10,
            filled_count: 9,
        }));
        assert!(is_wave_full(&WaveCapacity {
            quota: 10,
            filled_count: 10,
        }));
        assert!(is_wave_full(&WaveCapacity {
            quota: 10,
            filled_count: 12,
        }));
    }

    #[test]
    fn picks_earliest_non_full_future_wave_in_same_academic_year() -> TestResult {
        let (ay_a, ay_b, source_id) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        let jan = NaiveDate::from_ymd_opt(2026, 1, 1).ok_or("d")?;
        let feb = NaiveDate::from_ymd_opt(2026, 2, 1).ok_or("d")?;
        let mar = NaiveDate::from_ymd_opt(2026, 3, 1).ok_or("d")?;
        let apr = NaiveDate::from_ymd_opt(2026, 4, 1).ok_or("d")?;
        let (wrong_ay, full_feb, open_apr, open_mar) = (
            Uuid::new_v4(),
            Uuid::new_v4(),
            Uuid::new_v4(),
            Uuid::new_v4(),
        );

        let candidates = vec![
            cand(source_id, ay_a, jan, 10, 0),
            cand(wrong_ay, ay_b, feb, 10, 0),
            cand(full_feb, ay_a, feb, 5, 5),
            cand(open_apr, ay_a, apr, 10, 2),
            cand(open_mar, ay_a, mar, 10, 4),
        ];

        let picked = pick_target_wave(source_id, ay_a, jan, &candidates).ok_or("expected pick")?;
        assert_eq!(picked.id, open_mar);
        assert!(pick_target_wave(source_id, ay_a, apr, &candidates).is_none());
        Ok(())
    }
}
