use uuid::Uuid;

use crate::modules::bills::BillRow;
use crate::modules::reports::domain::PayerDirectoryEntry;
use crate::platform::admission_lookup::AdmissionApplicationRef;
use crate::platform::student_lookup::{StudentLookupRef, StudentRef, StudentStatusFilter};
use crate::shared::enums::PayerKind;

pub(super) fn to_student_lookup_ref(ref_item: &StudentRef) -> StudentLookupRef {
    StudentLookupRef {
        id: ref_item.id,
        user_id: ref_item.user_id,
        nis: ref_item.nis.clone(),
        nisn: String::new(),
        status: StudentStatusFilter::Active,
        grade_id: None,
        grade_name: None,
        full_name: ref_item.full_name.clone(),
    }
}

pub(super) fn to_payer_directory_entry(
    user_id: Uuid,
    student: Option<&StudentLookupRef>,
    admission: Option<&AdmissionApplicationRef>,
    fallback: Option<&BillRow>,
) -> PayerDirectoryEntry {
    if let Some(stu) = student {
        return from_student(user_id, stu, fallback);
    }
    if let Some(app) = admission {
        return from_admission(user_id, app, fallback);
    }
    from_fallback(user_id, fallback)
}

fn from_student(
    user_id: Uuid,
    stu: &StudentLookupRef,
    fallback: Option<&BillRow>,
) -> PayerDirectoryEntry {
    PayerDirectoryEntry {
        user_id,
        payer_kind: PayerKind::Student,
        name: stu
            .full_name
            .clone()
            .or_else(|| fallback.map(|b| b.payer_name_snapshot.clone()))
            .unwrap_or_default(),
        nis: Some(stu.nis.clone()),
        registration_number: None,
        payer_code: stu.nis.clone(),
        grade_name: stu.grade_name.clone(),
        wave_name: None,
        student_id: Some(stu.id),
        admission_application_id: fallback.and_then(|b| b.admission_application_id),
        student_status: Some(stu.status),
    }
}

fn from_admission(
    user_id: Uuid,
    app: &AdmissionApplicationRef,
    fallback: Option<&BillRow>,
) -> PayerDirectoryEntry {
    PayerDirectoryEntry {
        user_id,
        payer_kind: PayerKind::Applicant,
        name: app.full_name.clone(),
        nis: None,
        registration_number: Some(app.registration_number.clone()),
        payer_code: app.registration_number.clone(),
        grade_name: None,
        wave_name: app.wave_name.clone(),
        student_id: fallback.and_then(|b| b.student_id),
        admission_application_id: Some(app.id),
        student_status: None,
    }
}

fn from_fallback(user_id: Uuid, fallback: Option<&BillRow>) -> PayerDirectoryEntry {
    let payer_kind = fallback.map_or(PayerKind::Student, |b| b.payer_kind);
    let payer_code = fallback
        .map(|b| b.payer_code_snapshot.clone())
        .unwrap_or_default();
    PayerDirectoryEntry {
        user_id,
        payer_kind,
        name: fallback
            .map(|b| b.payer_name_snapshot.clone())
            .unwrap_or_default(),
        nis: (payer_kind == PayerKind::Student).then(|| payer_code.clone()),
        registration_number: (payer_kind == PayerKind::Applicant).then(|| payer_code.clone()),
        payer_code,
        grade_name: None,
        wave_name: None,
        student_id: fallback.and_then(|b| b.student_id),
        admission_application_id: fallback.and_then(|b| b.admission_application_id),
        student_status: None,
    }
}
