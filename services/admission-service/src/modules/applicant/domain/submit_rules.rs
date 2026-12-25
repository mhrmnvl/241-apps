use std::collections::HashMap;

use platform_core::error::Refusal;
use uuid::Uuid;

use super::dto_detail::ApplicationDetailDto;
use super::parents::{ParentFacts, parent_gaps};
use crate::modules::document_types::DocumentTypeRow;
use crate::shared::enums::{AdmissionDocumentStatus, ParentRelation};

fn has_text(val: Option<&str>) -> bool {
    val.is_some_and(|s| !s.trim().is_empty())
}

fn missing_student_fields(app: &ApplicationDetailDto) -> Vec<&'static str> {
    let checks = [
        (!app.full_name.trim().is_empty(), "fullName"),
        (app.gender.is_some(), "gender"),
        (has_text(app.birth_place.as_deref()), "birthPlace"),
        (app.birth_date.is_some(), "birthDate"),
        (has_text(app.nik.as_deref()), "nik"),
        (app.religion_id.is_some(), "religion"),
        (has_text(app.street.as_deref()), "street"),
        (has_text(app.rt.as_deref()), "rt"),
        (has_text(app.rw.as_deref()), "rw"),
        (app.student_residence_id.is_some(), "studentResidence"),
        (app.travel_distance_id.is_some(), "travelDistance"),
        (app.travel_time_id.is_some(), "travelTime"),
        (app.transportation_id.is_some(), "transportation"),
        (app.financing_source_id.is_some(), "financingSource"),
        (
            has_text(app.previous_school_name.as_deref()),
            "previousSchoolName",
        ),
        (app.graduation_year.is_some(), "graduationYear"),
    ];
    let mut missing: Vec<&'static str> = checks
        .into_iter()
        .filter(|(present, _)| !present)
        .map(|(_, field)| field)
        .collect();

    if !has_text(app.province_code.as_deref())
        || !has_text(app.regency_code.as_deref())
        || !has_text(app.district_code.as_deref())
        || !has_text(app.village_code.as_deref())
    {
        missing.push("region");
    }
    missing
}

pub(crate) fn submission_problems(
    app: &ApplicationDetailDto,
    life_status_names: &HashMap<Uuid, String>,
    required_doc_types: &[DocumentTypeRow],
) -> Vec<Refusal> {
    let mut missing = missing_student_fields(app);
    for (rel, parent_field, status_field) in [
        (ParentRelation::Father, "father", "fatherStatus"),
        (ParentRelation::Mother, "mother", "motherStatus"),
    ] {
        match app.parents.iter().find(|p| p.relation == rel) {
            None => missing.push(parent_field),
            Some(parent) if parent.life_status_id.is_none() => {
                missing.push(status_field);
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
    let gaps = parent_gaps(&facts, app.nik.as_deref(), |id| {
        id.and_then(|uid| life_status_names.get(&uid).map(String::as_str))
    });
    missing.extend(gaps.missing);

    let mut problems = Vec::new();
    if !missing.is_empty() {
        problems.push(Refusal::new("FIELDS_MISSING").with("field", missing));
    }
    problems.extend(gaps.problems);
    problems.extend(document_problems(app, required_doc_types));
    problems
}

fn document_problems(
    app: &ApplicationDetailDto,
    required_doc_types: &[DocumentTypeRow],
) -> Vec<Refusal> {
    let mut not_uploaded = Vec::new();
    let mut rejected = Vec::new();

    for doc_type in required_doc_types {
        match app
            .documents
            .iter()
            .find(|d| d.document_type_id == doc_type.id)
        {
            None => not_uploaded.push(doc_type.name.as_str()),
            Some(doc) if doc.status == AdmissionDocumentStatus::Rejected => {
                rejected.push(doc_type.name.as_str());
            }
            Some(_) => {}
        }
    }

    let mut problems = Vec::new();
    if !not_uploaded.is_empty() {
        problems.push(Refusal::new("DOCUMENTS_MISSING").with("documents", not_uploaded));
    }
    if !rejected.is_empty() {
        problems.push(Refusal::new("DOCUMENTS_REJECTED").with("documents", rejected));
    }
    problems
}

#[cfg(test)]
mod tests {
    use jiff::Timestamp;

    use super::*;
    use crate::modules::applicant::domain::dto_parts::{
        AdmissionDocumentDto, ApplicationParentDto,
    };
    use crate::modules::document_types::DocumentTypeSummaryDto;
    use crate::shared::enums::{AdmissionDocumentRequirement, AdmissionStatus};
    use platform_core::gender::UserGender;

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
            verified_by_name: None,
            verified_at: None,
            decided_by_id: None,
            decided_by_name: None,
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
            verified_by_name: None,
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

        let missing = |fields: &[&str]| Refusal::new("FIELDS_MISSING").with("field", fields);
        assert_eq!(
            submission_problems(&app, &HashMap::new(), &[req_doc]),
            [
                missing(&["nik", "region", "father", "mother", "guardian"]),
                Refusal::new("DOCUMENTS_REJECTED").with("documents", ["Pas Foto"]),
            ]
        );

        app.parents.push(father_stub(app.id));
        let with_father = submission_problems(&app, &HashMap::new(), &[]);
        assert_eq!(
            with_father[0],
            missing(&[
                "nik",
                "region",
                "fatherStatus",
                "mother",
                "guardianNik",
                "guardianBirthPlace",
                "guardianBirthDate",
                "guardianOccupation",
                "guardianPhone",
            ])
        );
    }
}
