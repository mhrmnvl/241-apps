use uuid::Uuid;

use crate::modules::bills::BillRow;
use crate::modules::reports::domain::{PayerDirectoryEntry, ResolvedStudent};
use crate::platform::admission_lookup::AdmissionApplicationRef;
use crate::platform::student_lookup::{StudentLookupRef, StudentRef};
use crate::shared::enums::PayerKind;

pub(super) fn from_lookup_ref(item: StudentLookupRef) -> ResolvedStudent {
    ResolvedStudent {
        id: item.id,
        user_id: item.user_id,
        nis: item.nis,
        status: Some(item.status),
        grade_name: item.grade_name,
        full_name: item.full_name,
    }
}

pub(super) fn from_student_ref(ref_item: &StudentRef) -> ResolvedStudent {
    ResolvedStudent {
        id: ref_item.id,
        user_id: ref_item.user_id,
        nis: ref_item.nis.clone(),
        status: None,
        grade_name: None,
        full_name: ref_item.full_name.clone(),
    }
}

pub(super) fn to_payer_directory_entry(
    user_id: Uuid,
    student: Option<&ResolvedStudent>,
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
    stu: &ResolvedStudent,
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
        student_status: stu.status,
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

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::{from_lookup_ref, from_student_ref, to_payer_directory_entry};
    use crate::platform::student_lookup::{StudentLookupRef, StudentRef, StudentStatusFilter};

    #[test]
    fn from_student_ref_does_not_fabricate_active_status() {
        let user_id = Uuid::new_v4();
        let student_ref = StudentRef {
            id: Uuid::new_v4(),
            user_id,
            nis: "2410099".to_owned(),
            full_name: Some("Alumni Satu".to_owned()),
        };
        let resolved = from_student_ref(&student_ref);
        assert_eq!(resolved.status, None);
        assert_eq!(resolved.grade_name, None);
        assert_eq!(resolved.full_name.as_deref(), Some("Alumni Satu"));
        let entry = to_payer_directory_entry(user_id, Some(&resolved), None, None);
        assert_eq!(entry.student_status, None);
        assert_eq!(entry.nis.as_deref(), Some("2410099"));
    }

    #[test]
    fn from_lookup_ref_preserves_status_and_grade_name() {
        let user_id = Uuid::new_v4();
        let lookup_ref = StudentLookupRef {
            id: Uuid::new_v4(),
            user_id,
            nis: "2410100".to_owned(),
            nisn: "0010100".to_owned(),
            status: StudentStatusFilter::Graduated,
            grade_id: Some(Uuid::new_v4()),
            grade_name: Some("Kelas 9".to_owned()),
            full_name: Some("Alumni Dua".to_owned()),
        };
        let resolved = from_lookup_ref(lookup_ref);
        assert_eq!(resolved.status, Some(StudentStatusFilter::Graduated));
        assert_eq!(resolved.grade_name.as_deref(), Some("Kelas 9"));
        let entry = to_payer_directory_entry(user_id, Some(&resolved), None, None);
        assert_eq!(entry.student_status, Some(StudentStatusFilter::Graduated));
        assert_eq!(entry.grade_name.as_deref(), Some("Kelas 9"));
    }
}
