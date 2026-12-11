use std::collections::HashMap;

use uuid::Uuid;

use super::dto_detail::ApplicationDetailDto;
use super::parents::{ParentFacts, parent_gaps};
use crate::modules::document_types::DocumentTypeRow;
use crate::shared::enums::{AdmissionDocumentStatus, ParentRelation};

fn has_text(val: Option<&str>) -> bool {
    val.is_some_and(|s| !s.trim().is_empty())
}

fn missing_student_fields(app: &ApplicationDetailDto) -> Vec<String> {
    let checks = [
        (!app.full_name.trim().is_empty(), "Nama lengkap"),
        (app.gender.is_some(), "Jenis kelamin"),
        (has_text(app.birth_place.as_deref()), "Tempat lahir"),
        (app.birth_date.is_some(), "Tanggal lahir"),
        (has_text(app.nik.as_deref()), "NIK"),
        (app.religion_id.is_some(), "Agama"),
        (has_text(app.street.as_deref()), "Alamat (jalan)"),
        (has_text(app.rt.as_deref()), "RT"),
        (has_text(app.rw.as_deref()), "RW"),
        (app.student_residence_id.is_some(), "Status tempat tinggal"),
        (app.travel_distance_id.is_some(), "Jarak tempat tinggal"),
        (app.travel_time_id.is_some(), "Waktu tempuh"),
        (app.transportation_id.is_some(), "Transportasi"),
        (app.financing_source_id.is_some(), "Yang membiayai sekolah"),
        (
            has_text(app.previous_school_name.as_deref()),
            "Nama sekolah asal",
        ),
        (app.graduation_year.is_some(), "Tahun lulus"),
    ];
    let mut missing: Vec<String> = checks
        .into_iter()
        .filter(|(ok, _)| !*ok)
        .map(|(_, label)| label.to_owned())
        .collect();

    if !has_text(app.province_code.as_deref())
        || !has_text(app.regency_code.as_deref())
        || !has_text(app.district_code.as_deref())
        || !has_text(app.village_code.as_deref())
    {
        missing.push("Wilayah alamat (provinsi s.d. desa/kelurahan)".to_owned());
    }
    missing
}

pub fn missing_submission_fields(
    app: &ApplicationDetailDto,
    life_status_names: &HashMap<Uuid, String>,
    required_doc_types: &[DocumentTypeRow],
) -> Vec<String> {
    let mut missing = missing_student_fields(app);
    for (rel, data_label, status_label) in [
        (ParentRelation::Father, "Data ayah", "Status ayah"),
        (ParentRelation::Mother, "Data ibu", "Status ibu"),
    ] {
        match app.parents.iter().find(|p| p.relation == rel) {
            None => missing.push(data_label.to_owned()),
            Some(parent) if parent.life_status_id.is_none() => {
                missing.push(status_label.to_owned());
            }
            Some(_) => {}
        }
    }

    let facts: Vec<ParentFacts<'_>> = app
        .parents
        .iter()
        .map(|p| ParentFacts {
            relation: p.relation,
            name: &p.name,
            nik: p.nik.as_deref(),
            birth_place: p.birth_place.as_deref(),
            birth_date: p
                .birth_date
                .map(|dt| dt.to_zoned_datetime(jiff::tz::TimeZone::UTC).date()),
            occupation_id: p.occupation_id,
            phone: p.phone.as_deref(),
            life_status_id: p.life_status_id,
            is_primary: p.is_primary,
        })
        .collect();
    missing.extend(parent_gaps(&facts, app.nik.as_deref(), |id| {
        id.and_then(|uid| life_status_names.get(&uid).map(String::as_str))
    }));

    for doc_type in required_doc_types {
        match app
            .documents
            .iter()
            .find(|d| d.document_type_id == doc_type.id)
        {
            None => missing.push(format!("Berkas {}", doc_type.name)),
            Some(doc) if doc.status == AdmissionDocumentStatus::Rejected => {
                missing.push(format!("Berkas {} (ditolak, unggah ulang)", doc_type.name));
            }
            Some(_) => {}
        }
    }
    missing
}

#[cfg(test)]
mod tests {
    use jiff::Timestamp;

    use super::*;
    use crate::modules::applicant::domain::dto_parts::{
        AdmissionDocumentDto, ApplicationParentDto,
    };
    use crate::modules::document_types::DocumentTypeSummaryDto;
    use crate::shared::enums::{AdmissionDocumentRequirement, AdmissionStatus, UserGender};

    #[expect(
        clippy::too_many_lines,
        reason = "test fixture constructs full 57-field ApplicationDetailDto"
    )]
    fn base_app() -> ApplicationDetailDto {
        let oid = Uuid::new_v4();
        let now = Timestamp::now();
        ApplicationDetailDto {
            id: Uuid::new_v4(),
            user_id: Uuid::new_v4(),
            wave_id: Uuid::new_v4(),
            registration_number: "G1-0001".to_owned(),
            status: AdmissionStatus::Draft,
            admission_type: None,
            target_grade_id: None,
            target_grade_level: None,
            nis: None,
            full_name: "Ahmad".to_owned(),
            nickname: None,
            gender: Some(UserGender::Male),
            birth_place: Some("Bandung".to_owned()),
            birth_date: Some(now),
            nik: Some("3204101204130001".to_owned()),
            nisn: None,
            religion_id: Some(oid),
            religion: None,
            phone: None,
            email: None,
            child_order: None,
            sibling_count: None,
            street: Some("Jl. 1".to_owned()),
            rt: Some("01".to_owned()),
            rw: Some("02".to_owned()),
            village: Some("V".to_owned()),
            district: Some("D".to_owned()),
            city: Some("C".to_owned()),
            province: Some("P".to_owned()),
            postal_code: None,
            province_code: Some("32".to_owned()),
            regency_code: Some("32.04".to_owned()),
            district_code: Some("32.04.10".to_owned()),
            village_code: Some("32.04.10.2001".to_owned()),
            hobby: None,
            aspiration: None,
            financing_source_id: Some(oid),
            disability_type_id: None,
            special_need_id: None,
            student_residence_id: Some(oid),
            travel_distance_id: Some(oid),
            travel_time_id: Some(oid),
            transportation_id: Some(oid),
            previous_school_name: Some("MI".to_owned()),
            previous_school_npsn: None,
            previous_school_address: None,
            graduation_year: Some(2026),
            submitted_at: None,
            revision_note: None,
            verified_by_id: None,
            verified_at: None,
            decided_by_id: None,
            decided_at: None,
            decision_note: None,
            enrolled_student_id: None,
            enrolled_at: None,
            created_at: now,
            updated_at: now,
            user: None,
            wave: None,
            parents: Vec::new(),
            achievements: Vec::new(),
            scholarships: Vec::new(),
            documents: Vec::new(),
            payment: None,
        }
    }

    fn father_stub(application_id: Uuid) -> ApplicationParentDto {
        let now = Timestamp::now();
        ApplicationParentDto {
            id: Uuid::new_v4(),
            application_id,
            relation: ParentRelation::Father,
            name: "Budi".to_owned(),
            nik: None,
            birth_place: None,
            birth_date: None,
            phone: None,
            occupation_id: None,
            education_id: None,
            income_range_id: None,
            life_status_id: None,
            domicile_id: None,
            residence_id: None,
            same_address_as_student: true,
            street: None,
            rt: None,
            rw: None,
            village: None,
            district: None,
            city: None,
            province: None,
            postal_code: None,
            province_code: None,
            regency_code: None,
            district_code: None,
            village_code: None,
            is_primary: true,
            occupation: None,
            education: None,
            created_at: now,
            updated_at: now,
        }
    }

    fn rejected_doc_fixture(application_id: Uuid) -> (DocumentTypeRow, AdmissionDocumentDto) {
        let doc_type_id = Uuid::new_v4();
        let row = DocumentTypeRow {
            id: doc_type_id,
            code: "PHOTO".to_owned(),
            name: "Pas Foto".to_owned(),
            is_required: true,
            requirement: AdmissionDocumentRequirement::Required,
            late_due_months: None,
            sort_order: 1,
            is_active: true,
            document_count: 0,
        };
        let doc = AdmissionDocumentDto {
            id: Uuid::new_v4(),
            application_id,
            document_type_id: doc_type_id,
            file_id: None,
            status: AdmissionDocumentStatus::Rejected,
            note: None,
            verified_by_id: None,
            verified_at: None,
            document_type: DocumentTypeSummaryDto {
                id: doc_type_id,
                code: "PHOTO".to_owned(),
                name: "Pas Foto".to_owned(),
                is_required: true,
                requirement: AdmissionDocumentRequirement::Required,
                late_due_months: None,
                sort_order: 1,
                is_active: true,
            },
            file: None,
        };
        (row, doc)
    }

    #[test]
    fn flags_missing_fields_parents_and_rejected_docs() {
        let mut app = base_app();
        app.nik = None;
        app.village_code = None;
        let (req_doc, rejected_doc) = rejected_doc_fixture(app.id);
        app.documents.push(rejected_doc);

        let gaps = missing_submission_fields(&app, &HashMap::new(), &[req_doc]);
        assert!(gaps.contains(&"NIK".to_owned()));
        assert!(gaps.iter().any(|g| g.contains("Wilayah alamat")));
        assert!(gaps.contains(&"Data ayah".to_owned()));
        assert!(gaps.contains(&"Data ibu".to_owned()));
        assert!(gaps.contains(&"Berkas Pas Foto (ditolak, unggah ulang)".to_owned()));

        app.parents.push(father_stub(app.id));
        let gaps2 = missing_submission_fields(&app, &HashMap::new(), &[]);
        assert!(gaps2.contains(&"Status ayah".to_owned()));
    }
}
