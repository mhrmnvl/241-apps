use chrono::{DateTime, SecondsFormat, Utc};
use platform_core::error::AppError;
use platform_core::patch::PatchField;

use super::models::{
    CorrectableField, DailyPresenceRow, PatchPlan, PresenceDayStatus, PresenceValueSource,
};

pub const MAX_NOTE_LEN: usize = 500;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorrectionChange {
    pub field: CorrectableField,
    pub previous_value: Option<String>,
    pub new_value: Option<String>,
}

fn ensure_note_len(val: String) -> Result<String, AppError> {
    if val.chars().count() > MAX_NOTE_LEN {
        return Err(AppError::bad_request_code(
            "INVALID_NOTE",
            format!("Catatan maksimal {MAX_NOTE_LEN} karakter"),
        ));
    }
    Ok(val)
}

pub fn validate_optional_note(raw: Option<String>) -> Result<Option<String>, AppError> {
    match raw.map(|v| v.trim().to_owned()).filter(|v| !v.is_empty()) {
        Some(trimmed) => Ok(Some(ensure_note_len(trimmed)?)),
        None => Ok(None),
    }
}

pub fn validate_patch_note(raw: PatchField<String>) -> Result<PatchField<String>, AppError> {
    match raw.normalize() {
        PatchField::Set(val) => Ok(PatchField::Set(ensure_note_len(val)?)),
        other => Ok(other),
    }
}

fn fmt_ts(dt: &DateTime<Utc>) -> String {
    dt.to_rfc3339_opts(SecondsFormat::AutoSi, true)
}

fn diff_patch_field<T: Clone>(
    field: CorrectableField,
    existing: Option<T>,
    existing_source: Option<PresenceValueSource>,
    patch: PatchField<T>,
    to_str: impl Fn(&T) -> String,
    changes: &mut Vec<CorrectionChange>,
) -> (Option<T>, Option<PresenceValueSource>) {
    let prev = existing.as_ref().map(&to_str);
    match patch {
        PatchField::Unchanged => (existing, existing_source),
        PatchField::Clear => {
            if prev.is_some() {
                changes.push(CorrectionChange {
                    field,
                    previous_value: prev,
                    new_value: None,
                });
                (None, None)
            } else {
                (existing, existing_source)
            }
        }
        PatchField::Set(val) => {
            let next_str = Some(to_str(&val));
            if prev == next_str {
                (existing, existing_source)
            } else {
                changes.push(CorrectionChange {
                    field,
                    previous_value: prev,
                    new_value: next_str,
                });
                (Some(val), Some(PresenceValueSource::Manual))
            }
        }
    }
}

fn diff_status(
    existing_status: PresenceDayStatus,
    existing_source: PresenceValueSource,
    patch: Option<PresenceDayStatus>,
    changes: &mut Vec<CorrectionChange>,
) -> (PresenceDayStatus, PresenceValueSource) {
    match patch {
        Some(next) if next != existing_status => {
            changes.push(CorrectionChange {
                field: CorrectableField::Status,
                previous_value: Some(existing_status.as_str().to_owned()),
                new_value: Some(next.as_str().to_owned()),
            });
            (next, PresenceValueSource::Manual)
        }
        _ => (existing_status, existing_source),
    }
}

fn apply_reset_rules(
    existing_late: i32,
    existing_early: i32,
    status_patch: Option<PresenceDayStatus>,
    check_out_cleared: bool,
) -> (i32, i32) {
    let mut late_minutes = existing_late;
    let mut early_leave_minutes = existing_early;
    if let Some(patched_status) = status_patch {
        if patched_status.is_non_late() {
            late_minutes = 0;
        }
        if patched_status.resets_early_leave() {
            early_leave_minutes = 0;
        }
    }
    if check_out_cleared {
        early_leave_minutes = 0;
    }
    (late_minutes, early_leave_minutes)
}

fn diff_all_fields(
    existing: &DailyPresenceRow,
    check_in_at: PatchField<DateTime<Utc>>,
    check_out_at: PatchField<DateTime<Utc>>,
    status_patch: Option<PresenceDayStatus>,
    note_patch: PatchField<String>,
    changes: &mut Vec<CorrectionChange>,
) -> PatchPlan {
    let check_out_cleared = matches!(check_out_at, PatchField::Clear);
    let (check_in_at, check_in_source) = diff_patch_field(
        CorrectableField::CheckInAt,
        existing.check_in_at,
        existing.check_in_source,
        check_in_at,
        fmt_ts,
        changes,
    );
    let (check_out_at, check_out_source) = diff_patch_field(
        CorrectableField::CheckOutAt,
        existing.check_out_at,
        existing.check_out_source,
        check_out_at,
        fmt_ts,
        changes,
    );
    let (status, status_source) = diff_status(
        existing.status,
        existing.status_source,
        status_patch,
        changes,
    );
    let (note, _) = diff_patch_field(
        CorrectableField::Note,
        existing.note.clone(),
        None,
        note_patch,
        String::to_owned,
        changes,
    );
    let (late_minutes, early_leave_minutes) = apply_reset_rules(
        existing.late_minutes,
        existing.early_leave_minutes,
        status_patch,
        check_out_cleared,
    );
    PatchPlan {
        check_in_at,
        check_out_at,
        check_in_source,
        check_out_source,
        status,
        status_source,
        late_minutes,
        early_leave_minutes,
        note,
        changes: Vec::new(),
    }
}

pub fn compute_patch_plan(
    existing: &DailyPresenceRow,
    check_in_at: PatchField<DateTime<Utc>>,
    check_out_at: PatchField<DateTime<Utc>>,
    status_patch: Option<PresenceDayStatus>,
    note_patch: PatchField<String>,
) -> Result<PatchPlan, AppError> {
    let validated_note = validate_patch_note(note_patch)?;
    let mut changes = Vec::new();
    let mut plan = diff_all_fields(
        existing,
        check_in_at,
        check_out_at,
        status_patch,
        validated_note,
        &mut changes,
    );
    if changes.is_empty() {
        return Err(AppError::bad_request_code(
            "NOTHING_TO_CHANGE",
            "Tidak ada perubahan data presensi",
        ));
    }
    plan.changes = changes;
    Ok(plan)
}

#[cfg(test)]
mod tests {
    use chrono::{NaiveDate, TimeZone};
    use uuid::Uuid;

    use super::*;
    use crate::modules::credentials::PresenceSubjectType;

    fn sample_row() -> DailyPresenceRow {
        let ts = Utc.with_ymd_and_hms(2026, 8, 10, 0, 20, 0).single();
        let out_ts = Utc.with_ymd_and_hms(2026, 8, 10, 6, 45, 0).single();
        DailyPresenceRow {
            id: Uuid::new_v4(),
            user_id: Uuid::new_v4(),
            subject_type: PresenceSubjectType::Employee,
            date: NaiveDate::from_ymd_opt(2026, 8, 10).unwrap_or(NaiveDate::MIN),
            check_in_at: ts,
            check_out_at: out_ts,
            check_in_source: Some(PresenceValueSource::Scan),
            check_out_source: Some(PresenceValueSource::Scan),
            status: PresenceDayStatus::Late,
            status_source: PresenceValueSource::Scan,
            late_minutes: 20,
            early_leave_minutes: 15,
            work_pattern_id: None,
            leave_request_id: None,
            note: Some("Awal".to_owned()),
            created_at: ts.unwrap_or_else(Utc::now),
            updated_at: ts.unwrap_or_else(Utc::now),
        }
    }

    #[test]
    fn validates_note_bounds() {
        assert_eq!(
            validate_optional_note(Some("   ".to_owned())).ok(),
            Some(None)
        );
        assert_eq!(
            validate_optional_note(Some("x".repeat(500)))
                .ok()
                .flatten()
                .map(|s| s.len()),
            Some(500)
        );
        assert!(validate_optional_note(Some("x".repeat(501))).is_err());
    }

    #[test]
    fn rejects_empty_diff() {
        let row = sample_row();
        let same_in = row
            .check_in_at
            .map_or(PatchField::Unchanged, PatchField::Set);
        let empty = compute_patch_plan(
            &row,
            same_in,
            PatchField::Unchanged,
            Some(PresenceDayStatus::Late),
            PatchField::Set("Awal".to_owned()),
        );
        assert!(empty.is_err());
    }

    #[test]
    fn applies_call_b2_resets() {
        let row = sample_row();
        let plan_present = compute_patch_plan(
            &row,
            PatchField::Unchanged,
            PatchField::Unchanged,
            Some(PresenceDayStatus::Present),
            PatchField::Unchanged,
        )
        .ok();
        assert_eq!(
            plan_present
                .as_ref()
                .map(|p| (p.late_minutes, p.early_leave_minutes, p.changes.len())),
            Some((0, 15, 1))
        );

        let plan_clear_out = compute_patch_plan(
            &row,
            PatchField::Unchanged,
            PatchField::Clear,
            None,
            PatchField::Unchanged,
        )
        .ok();
        assert_eq!(
            plan_clear_out.as_ref().map(|p| (
                p.late_minutes,
                p.early_leave_minutes,
                p.check_out_source
            )),
            Some((20, 0, None))
        );

        let plan_leave = compute_patch_plan(
            &row,
            PatchField::Unchanged,
            PatchField::Unchanged,
            Some(PresenceDayStatus::OnLeave),
            PatchField::Unchanged,
        )
        .ok();
        assert_eq!(
            plan_leave
                .as_ref()
                .map(|p| (p.late_minutes, p.early_leave_minutes)),
            Some((0, 0))
        );
    }
}
