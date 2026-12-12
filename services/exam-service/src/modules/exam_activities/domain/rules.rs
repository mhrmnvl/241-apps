use jiff::Timestamp;
use uuid::Uuid;

use crate::error::ExamError;
use crate::shared::policy::{ExamCategory, ExamType, category_of};

use super::{ActivityTokenMode, ExamEventStatus};

const ERR_EVENT_NOT_ALLOWED: &str = "Penilaian Harian dan Tugas tidak terhubung ke periode ujian.";
const ERR_FINAL_ADMIN_ONLY: &str =
    "Asesmen Sumatif Akhir Semester (ASAS) hanya dapat dibuat oleh tata usaha atau kurikulum.";
const ERR_EXAM_ADMIN_ONLY: &str =
    "Asesmen Sumatif Tengah Semester (ASTS) hanya dapat dibuat oleh panitia atau admin ujian.";
const ERR_MIDTERM_OUTSIDE_EVENT: &str = "Asesmen Sumatif Tengah Semester (ASTS) oleh panitia memerlukan periode ASTS yang sedang aktif dan berada di dalam rentang waktunya.";
const ERR_EVENT_REQUIRED: &str = "Kegiatan ujian wajib memilih periode ujian yang sejenis.";
const ERR_EVENT_SEMESTER_MISMATCH: &str =
    "Periode ujian harus berada di semester yang sama dengan kegiatan.";
const ERR_EVENT_WINDOW_MISMATCH: &str =
    "Jendela kegiatan ujian harus berada di dalam rentang waktu periode ujian.";
const ERR_PRESET_LOCKED_EXAM: &str = "Preset kegiatan ujian terkunci ke jenis ujiannya.";
const ERR_TOKEN_MODE_LOCKED: &str = "Kegiatan ujian wajib memakai token bergilir.";
const ERR_PRESET_LOCKED_NON_EXAM: &str =
    "Kegiatan non-ujian hanya dapat memakai preset Penilaian Harian atau Tugas.";
const ERR_EVENT_TYPE_NOT_EXAM: &str = "Periode ujian hanya untuk Asesmen Sumatif Tengah Semester (ASTS) atau Asesmen Sumatif Akhir Semester (ASAS).";
const ERR_EVENT_TYPE_LINKED: &str =
    "Jenis periode tidak dapat diganti karena sudah ada kegiatan atau jadwal yang terhubung.";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActivityEventRef {
    pub semester_id: Uuid,
    pub exam_type: ExamType,
    pub status: ExamEventStatus,
    pub starts_at: Timestamp,
    pub ends_at: Timestamp,
}

pub struct ActivityRuleCheck<'a> {
    pub exam_type: ExamType,
    pub preset_name: ExamType,
    pub token_mode: ActivityTokenMode,
    pub manage_all: bool,
    pub can_manage_events: bool,
    pub event: Option<&'a ActivityEventRef>,
    pub event_id: Option<Uuid>,
    pub semester_id: Uuid,
    pub starts_at: Timestamp,
    pub ends_at: Timestamp,
}

pub const fn types_in_category(category: ExamCategory) -> &'static [&'static str] {
    match category {
        ExamCategory::Exam => &["MIDTERM", "FINAL"],
        ExamCategory::NonExam => &["DAILY", "ASSIGNMENT"],
    }
}

fn assert_midterm_staff_window(input: &ActivityRuleCheck<'_>) -> Result<(), ExamError> {
    if !input.can_manage_events {
        return Err(ExamError::forbidden_code(
            "EXAM_ADMIN_ONLY",
            ERR_EXAM_ADMIN_ONLY,
        ));
    }
    let valid = input.event.is_some_and(|ev| {
        ev.exam_type == ExamType::Midterm
            && ev.status == ExamEventStatus::Active
            && input.starts_at >= ev.starts_at
            && input.ends_at <= ev.ends_at
    });
    valid.then_some(()).ok_or_else(|| {
        ExamError::unprocessable_code("MIDTERM_OUTSIDE_EVENT", ERR_MIDTERM_OUTSIDE_EVENT)
    })
}

fn assert_exam_event_match(input: &ActivityRuleCheck<'_>) -> Result<(), ExamError> {
    let Some(ev) = input.event.filter(|ev| ev.exam_type == input.exam_type) else {
        return Err(ExamError::unprocessable_code(
            "EVENT_REQUIRED",
            ERR_EVENT_REQUIRED,
        ));
    };
    if ev.semester_id != input.semester_id {
        return Err(ExamError::unprocessable_code(
            "EVENT_SEMESTER_MISMATCH",
            ERR_EVENT_SEMESTER_MISMATCH,
        ));
    }
    if input.starts_at < ev.starts_at || input.ends_at > ev.ends_at {
        return Err(ExamError::unprocessable_code(
            "EVENT_WINDOW_MISMATCH",
            ERR_EVENT_WINDOW_MISMATCH,
        ));
    }
    Ok(())
}

pub fn assert_type_allowed(input: &ActivityRuleCheck<'_>) -> Result<(), ExamError> {
    if category_of(input.exam_type) == ExamCategory::NonExam && input.event_id.is_some() {
        return Err(ExamError::unprocessable_code(
            "EVENT_NOT_ALLOWED",
            ERR_EVENT_NOT_ALLOWED,
        ));
    }
    if input.exam_type == ExamType::Final && !input.manage_all {
        return Err(ExamError::forbidden_code(
            "FINAL_ADMIN_ONLY",
            ERR_FINAL_ADMIN_ONLY,
        ));
    }
    if input.exam_type == ExamType::Midterm && !input.manage_all {
        assert_midterm_staff_window(input)?;
    }
    if category_of(input.exam_type) == ExamCategory::Exam {
        assert_exam_event_match(input)?;
    }
    Ok(())
}

pub fn assert_activity_allowed(input: &ActivityRuleCheck<'_>) -> Result<(), ExamError> {
    assert_type_allowed(input)?;
    if category_of(input.exam_type) == ExamCategory::Exam {
        if input.preset_name != input.exam_type {
            return Err(ExamError::unprocessable_code(
                "PRESET_LOCKED",
                ERR_PRESET_LOCKED_EXAM,
            ));
        }
        if input.token_mode != ActivityTokenMode::Rotating {
            return Err(ExamError::unprocessable_code(
                "TOKEN_MODE_LOCKED",
                ERR_TOKEN_MODE_LOCKED,
            ));
        }
    } else if category_of(input.preset_name) == ExamCategory::Exam {
        return Err(ExamError::unprocessable_code(
            "PRESET_LOCKED",
            ERR_PRESET_LOCKED_NON_EXAM,
        ));
    }
    Ok(())
}

pub fn assert_exam_event_type(exam_type: ExamType) -> Result<(), ExamError> {
    if category_of(exam_type) != ExamCategory::Exam {
        return Err(ExamError::unprocessable_code(
            "EVENT_TYPE_NOT_EXAM",
            ERR_EVENT_TYPE_NOT_EXAM,
        ));
    }
    Ok(())
}

pub fn assert_event_type_change_allowed(
    current: ExamType,
    next: ExamType,
    is_linked: bool,
) -> Result<(), ExamError> {
    assert_exam_event_type(next)?;
    if current != next && is_linked {
        return Err(ExamError::unprocessable_code(
            "EVENT_TYPE_LINKED",
            ERR_EVENT_TYPE_LINKED,
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use jiff::Timestamp;

    use super::*;

    fn ts(year: i16, month: i8, day: i8, hour: i8, min: i8) -> Timestamp {
        jiff::tz::TimeZone::UTC
            .to_timestamp(
                jiff::civil::Date::new(year, month, day)
                    .unwrap_or(jiff::civil::Date::MIN)
                    .at(hour, min, 0, 0),
            )
            .unwrap_or_else(|_| Timestamp::now())
    }

    fn active_midterm_event(semester_id: Uuid) -> ActivityEventRef {
        ActivityEventRef {
            semester_id,
            exam_type: ExamType::Midterm,
            status: ExamEventStatus::Active,
            starts_at: ts(2026, 11, 10, 1, 0),
            ends_at: ts(2026, 11, 10, 3, 0),
        }
    }

    fn base_rule(semester_id: Uuid, event: Option<&ActivityEventRef>) -> ActivityRuleCheck<'_> {
        ActivityRuleCheck {
            exam_type: ExamType::Midterm,
            preset_name: ExamType::Midterm,
            token_mode: ActivityTokenMode::Rotating,
            manage_all: true,
            can_manage_events: false,
            event,
            event_id: Some(Uuid::new_v4()),
            semester_id,
            starts_at: ts(2026, 11, 10, 1, 0),
            ends_at: ts(2026, 11, 10, 3, 0),
        }
    }

    #[test]
    fn category_of_and_types_in_category_partition_exam_types() {
        assert_eq!(category_of(ExamType::Midterm), ExamCategory::Exam);
        assert_eq!(category_of(ExamType::Final), ExamCategory::Exam);
        assert_eq!(category_of(ExamType::Daily), ExamCategory::NonExam);
        assert_eq!(category_of(ExamType::Assignment), ExamCategory::NonExam);
        assert_eq!(types_in_category(ExamCategory::Exam), &["MIDTERM", "FINAL"]);
        assert_eq!(
            types_in_category(ExamCategory::NonExam),
            &["DAILY", "ASSIGNMENT"]
        );
    }

    #[test]
    fn enforces_preset_lock_and_token_mode_lock() {
        let sem = Uuid::new_v4();
        let ev = active_midterm_event(sem);

        let mut midterm_daily = base_rule(sem, Some(&ev));
        midterm_daily.preset_name = ExamType::Daily;
        assert!(matches!(
            assert_activity_allowed(&midterm_daily),
            Err(ExamError::Unprocessable {
                code: Some("PRESET_LOCKED"),
                ..
            })
        ));

        let mut final_ev = ev.clone();
        final_ev.exam_type = ExamType::Final;
        let mut final_static = base_rule(sem, Some(&final_ev));
        final_static.exam_type = ExamType::Final;
        final_static.preset_name = ExamType::Final;
        final_static.token_mode = ActivityTokenMode::Static;
        assert!(matches!(
            assert_activity_allowed(&final_static),
            Err(ExamError::Unprocessable {
                code: Some("TOKEN_MODE_LOCKED"),
                ..
            })
        ));

        let daily_midterm = ActivityRuleCheck {
            exam_type: ExamType::Daily,
            preset_name: ExamType::Midterm,
            token_mode: ActivityTokenMode::Static,
            manage_all: false,
            can_manage_events: false,
            event: None,
            event_id: None,
            semester_id: sem,
            starts_at: ev.starts_at,
            ends_at: ev.ends_at,
        };
        assert!(matches!(
            assert_activity_allowed(&daily_midterm),
            Err(ExamError::Unprocessable {
                code: Some("PRESET_LOCKED"),
                ..
            })
        ));

        let daily_assign = ActivityRuleCheck {
            preset_name: ExamType::Assignment,
            ..daily_midterm
        };
        assert!(assert_activity_allowed(&daily_assign).is_ok());
    }

    #[test]
    fn enforces_final_and_midterm_role_permissions() {
        let sem = Uuid::new_v4();
        let ev = active_midterm_event(sem);
        let mut final_ev = ev.clone();
        final_ev.exam_type = ExamType::Final;

        let mut final_non_admin = base_rule(sem, Some(&final_ev));
        final_non_admin.exam_type = ExamType::Final;
        final_non_admin.preset_name = ExamType::Final;
        final_non_admin.manage_all = false;
        final_non_admin.can_manage_events = true;
        assert!(matches!(
            assert_activity_allowed(&final_non_admin),
            Err(ExamError::ForbiddenCode {
                code: "FINAL_ADMIN_ONLY",
                ..
            })
        ));

        let mut midterm_teacher = base_rule(sem, Some(&ev));
        midterm_teacher.manage_all = false;
        midterm_teacher.can_manage_events = false;
        assert!(matches!(
            assert_activity_allowed(&midterm_teacher),
            Err(ExamError::ForbiddenCode {
                code: "EXAM_ADMIN_ONLY",
                ..
            })
        ));
    }

    #[test]
    fn enforces_midterm_staff_active_event_window() {
        let sem = Uuid::new_v4();
        let ev = active_midterm_event(sem);
        let mut draft_ev = ev.clone();
        draft_ev.status = ExamEventStatus::Draft;
        let mut staff_draft = base_rule(sem, Some(&draft_ev));
        staff_draft.manage_all = false;
        staff_draft.can_manage_events = true;
        assert!(matches!(
            assert_activity_allowed(&staff_draft),
            Err(ExamError::Unprocessable {
                code: Some("MIDTERM_OUTSIDE_EVENT"),
                ..
            })
        ));

        let mut staff_outside = base_rule(sem, Some(&ev));
        staff_outside.manage_all = false;
        staff_outside.can_manage_events = true;
        staff_outside.ends_at = ts(2026, 11, 10, 3, 1);
        assert!(matches!(
            assert_activity_allowed(&staff_outside),
            Err(ExamError::Unprocessable {
                code: Some("MIDTERM_OUTSIDE_EVENT"),
                ..
            })
        ));

        let mut staff_ok = base_rule(sem, Some(&ev));
        staff_ok.manage_all = false;
        staff_ok.can_manage_events = true;
        assert!(assert_activity_allowed(&staff_ok).is_ok());
    }

    #[test]
    fn enforces_event_required_semester_and_window_mismatch() {
        let sem = Uuid::new_v4();
        let ev = active_midterm_event(sem);

        let mut missing_ev = base_rule(sem, None);
        missing_ev.event_id = None;
        assert!(matches!(
            assert_activity_allowed(&missing_ev),
            Err(ExamError::Unprocessable {
                code: Some("EVENT_REQUIRED"),
                ..
            })
        ));

        let mut wrong_sem = ev.clone();
        wrong_sem.semester_id = Uuid::new_v4();
        let sem_mismatch = base_rule(sem, Some(&wrong_sem));
        assert!(matches!(
            assert_activity_allowed(&sem_mismatch),
            Err(ExamError::Unprocessable {
                code: Some("EVENT_SEMESTER_MISMATCH"),
                ..
            })
        ));

        let mut win_mismatch = base_rule(sem, Some(&ev));
        win_mismatch.ends_at = ts(2026, 11, 10, 4, 0);
        assert!(matches!(
            assert_activity_allowed(&win_mismatch),
            Err(ExamError::Unprocessable {
                code: Some("EVENT_WINDOW_MISMATCH"),
                ..
            })
        ));
    }

    #[test]
    fn enforces_event_not_allowed_and_event_type_rules() {
        let sem = Uuid::new_v4();
        let ev = active_midterm_event(sem);
        let daily_with_ev = ActivityRuleCheck {
            exam_type: ExamType::Daily,
            preset_name: ExamType::Daily,
            token_mode: ActivityTokenMode::Static,
            manage_all: true,
            can_manage_events: true,
            event: None,
            event_id: Some(Uuid::new_v4()),
            semester_id: sem,
            starts_at: ev.starts_at,
            ends_at: ev.ends_at,
        };
        assert!(matches!(
            assert_activity_allowed(&daily_with_ev),
            Err(ExamError::Unprocessable {
                code: Some("EVENT_NOT_ALLOWED"),
                ..
            })
        ));
        assert!(matches!(
            assert_exam_event_type(ExamType::Daily),
            Err(ExamError::Unprocessable {
                code: Some("EVENT_TYPE_NOT_EXAM"),
                ..
            })
        ));
        assert!(assert_exam_event_type(ExamType::Midterm).is_ok());
        assert!(matches!(
            assert_event_type_change_allowed(ExamType::Midterm, ExamType::Final, true),
            Err(ExamError::Unprocessable {
                code: Some("EVENT_TYPE_LINKED"),
                ..
            })
        ));
        assert!(
            assert_event_type_change_allowed(ExamType::Midterm, ExamType::Midterm, true).is_ok()
        );
        assert!(
            assert_event_type_change_allowed(ExamType::Midterm, ExamType::Final, false).is_ok()
        );
    }
}
