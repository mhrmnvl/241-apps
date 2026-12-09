pub(crate) mod enums;
pub(crate) mod inputs;

use platform_core::error::AppError;
use platform_core::patch::PatchField;

pub(crate) use enums::{GatePassDirection, GatePassReasonCategory, GatePassSortBy, GatePassStatus};
pub(crate) use inputs::{CreateGatePassInput, UpdateGatePassInput};

pub(crate) fn format_gate_pass_number(year: i32, sequence: i32) -> String {
    format!("IZ-{year:04}-{sequence:04}")
}

fn is_transition_allowed(
    current: GatePassStatus,
    next_dir: GatePassDirection,
    next_status: GatePassStatus,
) -> bool {
    match current {
        GatePassStatus::Out | GatePassStatus::Completed => match next_status {
            GatePassStatus::Out | GatePassStatus::Returned => {
                next_dir == GatePassDirection::ExitReturn
            }
            GatePassStatus::Completed => next_dir == GatePassDirection::ExitEarly,
            GatePassStatus::Cancelled => true,
        },
        GatePassStatus::Returned => next_status == GatePassStatus::Returned,
        GatePassStatus::Cancelled => next_status == GatePassStatus::Cancelled,
    }
}

pub(crate) fn resolve_gate_pass_patch(
    current_direction: GatePassDirection,
    current_status: GatePassStatus,
    current_actual_return_time: Option<&str>,
    input: &UpdateGatePassInput,
) -> Result<(GatePassDirection, GatePassStatus), AppError> {
    let next_dir = input.direction.unwrap_or(current_direction);
    if next_dir != current_direction
        && !matches!(
            current_status,
            GatePassStatus::Out | GatePassStatus::Completed
        )
    {
        return Err(AppError::conflict(
            "INVALID_STATUS_TRANSITION",
            "Arah izin tidak dapat diubah pada status saat ini",
        ));
    }
    let next_status = input.status.unwrap_or_else(|| {
        if next_dir == current_direction {
            current_status
        } else {
            next_dir.initial_status()
        }
    });
    let has_actual = match &input.actual_return_time {
        PatchField::Unchanged => current_actual_return_time.is_some(),
        PatchField::Clear => false,
        PatchField::Set(_) => true,
    };
    if next_status == GatePassStatus::Returned && !has_actual {
        return Err(AppError::bad_request(
            "Jam kembali aktual (HH:mm) wajib diisi untuk status RETURNED",
        ));
    }
    if !is_transition_allowed(current_status, next_dir, next_status) {
        return Err(AppError::conflict(
            "INVALID_STATUS_TRANSITION",
            "Perubahan status izin keluar tidak diizinkan",
        ));
    }
    Ok((next_dir, next_status))
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;
    use chrono::NaiveDate;
    use uuid::Uuid;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    fn valid_create() -> CreateGatePassInput {
        CreateGatePassInput {
            student_id: Uuid::new_v4(),
            semester_id: None,
            pass_date: NaiveDate::from_ymd_opt(2026, 8, 12),
            direction: GatePassDirection::ExitReturn,
            reason_category: GatePassReasonCategory::Family,
            reason: "  Izin menghadiri acara keluarga  ".to_owned(),
            departure_time: " 09:30 ".to_owned(),
            expected_return_time: Some(" 13:00 ".to_owned()),
            pickup_person_name: Some("  Bapak Ahmad  ".to_owned()),
            pickup_person_relation: Some("  Ayah  ".to_owned()),
            notes: Some("   ".to_owned()),
        }
    }

    #[test]
    fn direction_initial_status_and_late_entry_rejected() {
        assert_eq!(
            GatePassDirection::ExitReturn.initial_status(),
            GatePassStatus::Out
        );
        assert_eq!(
            GatePassDirection::ExitEarly.initial_status(),
            GatePassStatus::Completed
        );
        assert!(serde_json::from_str::<GatePassDirection>("\"LATE_ENTRY\"").is_err());
    }

    #[test]
    fn format_gate_pass_number_uses_iz_prefix_and_zero_padding() {
        assert_eq!(format_gate_pass_number(2026, 3), "IZ-2026-0003");
        assert_eq!(format_gate_pass_number(2026, 12345), "IZ-2026-12345");
    }

    #[test]
    fn create_validates_reason_times_and_trims() -> TestResult {
        let mut blank_reason = valid_create();
        blank_reason.reason = "   \n ".to_owned();
        assert_eq!(
            blank_reason.validate().err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );

        for bad in ["25:00", "9:30", "12:60", "ab:cd", ""] {
            let mut bad_dep = valid_create();
            bad_dep.departure_time = bad.to_owned();
            assert_eq!(
                bad_dep.validate().err().map(|e| e.status_code()),
                Some(StatusCode::BAD_REQUEST)
            );
        }

        let mut bad_ret = valid_create();
        bad_ret.expected_return_time = Some("24:00".to_owned());
        assert_eq!(
            bad_ret.validate().err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );

        let clean = valid_create().validate()?;
        assert_eq!(clean.reason, "Izin menghadiri acara keluarga");
        assert_eq!(clean.departure_time, "09:30");
        assert_eq!(clean.expected_return_time.as_deref(), Some("13:00"));
        assert_eq!(clean.pickup_person_name.as_deref(), Some("Bapak Ahmad"));
        assert_eq!(clean.pickup_person_relation.as_deref(), Some("Ayah"));
        assert!(clean.notes.is_none());
        Ok(())
    }

    #[test]
    fn returned_requires_actual_return_time() -> TestResult {
        let missing_actual = UpdateGatePassInput {
            status: Some(GatePassStatus::Returned),
            ..UpdateGatePassInput::default()
        }
        .validate()?;
        assert_eq!(
            resolve_gate_pass_patch(
                GatePassDirection::ExitReturn,
                GatePassStatus::Out,
                None,
                &missing_actual,
            )
            .err()
            .map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );

        let valid_return = UpdateGatePassInput {
            status: Some(GatePassStatus::Returned),
            actual_return_time: PatchField::Set(" 12:15 ".to_owned()),
            ..UpdateGatePassInput::default()
        }
        .validate()?;
        assert_eq!(
            valid_return.actual_return_time,
            PatchField::Set("12:15".to_owned())
        );
        assert_eq!(
            resolve_gate_pass_patch(
                GatePassDirection::ExitReturn,
                GatePassStatus::Out,
                None,
                &valid_return,
            )?,
            (GatePassDirection::ExitReturn, GatePassStatus::Returned)
        );
        Ok(())
    }

    #[test]
    fn returned_rejects_invalid_or_cleared_actual_return_time() -> TestResult {
        let invalid_actual = UpdateGatePassInput {
            status: Some(GatePassStatus::Returned),
            actual_return_time: PatchField::Set("99:00".to_owned()),
            ..UpdateGatePassInput::default()
        };
        assert_eq!(
            invalid_actual.validate().err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );

        let clear_actual_on_returned = UpdateGatePassInput {
            actual_return_time: PatchField::Clear,
            ..UpdateGatePassInput::default()
        }
        .validate()?;
        assert_eq!(
            resolve_gate_pass_patch(
                GatePassDirection::ExitReturn,
                GatePassStatus::Returned,
                Some("12:15"),
                &clear_actual_on_returned,
            )
            .err()
            .map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );
        Ok(())
    }

    #[test]
    fn cancelled_allowed_from_out_and_completed_only() -> TestResult {
        let cancel_patch = UpdateGatePassInput {
            status: Some(GatePassStatus::Cancelled),
            ..UpdateGatePassInput::default()
        }
        .validate()?;
        assert_eq!(
            resolve_gate_pass_patch(
                GatePassDirection::ExitReturn,
                GatePassStatus::Out,
                None,
                &cancel_patch,
            )?,
            (GatePassDirection::ExitReturn, GatePassStatus::Cancelled)
        );
        assert_eq!(
            resolve_gate_pass_patch(
                GatePassDirection::ExitEarly,
                GatePassStatus::Completed,
                None,
                &cancel_patch,
            )?,
            (GatePassDirection::ExitEarly, GatePassStatus::Cancelled)
        );
        assert_eq!(
            resolve_gate_pass_patch(
                GatePassDirection::ExitReturn,
                GatePassStatus::Returned,
                Some("12:15"),
                &cancel_patch,
            )
            .err()
            .map(|e| e.status_code()),
            Some(StatusCode::CONFLICT)
        );
        Ok(())
    }

    #[test]
    fn sort_by_deserializes_screaming_and_camel_case() -> TestResult {
        let s1: GatePassSortBy = serde_json::from_str("\"PASS_DATE\"")?;
        let s2: GatePassSortBy = serde_json::from_str("\"passDate\"")?;
        let d1: GatePassSortBy = serde_json::from_str("\"DEPARTURE_TIME\"")?;
        let d2: GatePassSortBy = serde_json::from_str("\"departureTime\"")?;
        assert_eq!(s1, GatePassSortBy::PassDate);
        assert_eq!(s2, GatePassSortBy::PassDate);
        assert_eq!(d1, GatePassSortBy::DepartureTime);
        assert_eq!(d2, GatePassSortBy::DepartureTime);
        assert_eq!(
            serde_json::to_string(&GatePassSortBy::PassDate)?,
            "\"PASS_DATE\""
        );
        Ok(())
    }
}
