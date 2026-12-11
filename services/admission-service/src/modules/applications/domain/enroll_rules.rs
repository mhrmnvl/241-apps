use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::applicant::{ApplicationDetailDto, ApplicationParentDto};
use crate::platform::student_enrollment::{
    EnrollAddressPayload, EnrollParentPayload, EnrollProfilePayload, EnrollStudentPayload,
    legacy_income_for,
};

fn non_empty_trimmed(raw: Option<&str>) -> Option<String> {
    raw.map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

pub fn is_eligible_parent(parent: &ApplicationParentDto) -> bool {
    non_empty_trimmed(parent.nik.as_deref()).is_some()
        && non_empty_trimmed(parent.birth_place.as_deref()).is_some()
        && parent.birth_date.is_some()
        && parent.occupation_id.is_some()
}

pub fn has_complete_address(app: &ApplicationDetailDto) -> bool {
    [
        app.street.as_deref(),
        app.rt.as_deref(),
        app.rw.as_deref(),
        app.village.as_deref(),
        app.district.as_deref(),
        app.city.as_deref(),
        app.province.as_deref(),
        app.postal_code.as_deref(),
    ]
    .into_iter()
    .all(|field| non_empty_trimmed(field).is_some())
}

fn build_address_payload(app: &ApplicationDetailDto) -> Option<EnrollAddressPayload> {
    if !has_complete_address(app) {
        return None;
    }
    Some(EnrollAddressPayload {
        street: non_empty_trimmed(app.street.as_deref())?,
        rt: non_empty_trimmed(app.rt.as_deref())?,
        rw: non_empty_trimmed(app.rw.as_deref())?,
        village: non_empty_trimmed(app.village.as_deref())?,
        district: non_empty_trimmed(app.district.as_deref())?,
        city: non_empty_trimmed(app.city.as_deref())?,
        province: non_empty_trimmed(app.province.as_deref())?,
        country: None,
        postal_code: non_empty_trimmed(app.postal_code.as_deref())?,
    })
}

fn map_parent(p: &ApplicationParentDto) -> Option<EnrollParentPayload> {
    if !is_eligible_parent(p) {
        return None;
    }
    Some(EnrollParentPayload {
        name: p.name.trim().to_owned(),
        nik: non_empty_trimmed(p.nik.as_deref())?,
        birth_place: non_empty_trimmed(p.birth_place.as_deref())?,
        birth_date: p
            .birth_date?
            .to_zoned_datetime(jiff::tz::TimeZone::UTC)
            .date(),
        email: None,
        phone: non_empty_trimmed(p.phone.as_deref()),
        occupation_id: p.occupation_id?,
        education_id: p.education_id,
        income: legacy_income_for(p.income_range_id).map(str::to_owned),
        relation: p.relation,
        is_primary: p.is_primary,
    })
}

pub fn build_enroll_payload(
    app: &ApplicationDetailDto,
    nis: &str,
    nisn: &str,
    grade_id: Uuid,
    classroom_id: Option<Uuid>,
) -> Result<EnrollStudentPayload, AppError> {
    let gender = app.gender.ok_or_else(|| {
        AppError::bad_request(
            "Data profil pendaftar belum lengkap (jenis kelamin, tempat dan tanggal lahir)",
        )
    })?;
    let birth_place = non_empty_trimmed(app.birth_place.as_deref()).ok_or_else(|| {
        AppError::bad_request(
            "Data profil pendaftar belum lengkap (jenis kelamin, tempat dan tanggal lahir)",
        )
    })?;
    let birth_date = app
        .birth_date
        .map(|dt| dt.to_zoned_datetime(jiff::tz::TimeZone::UTC).date())
        .ok_or_else(|| {
            AppError::bad_request(
                "Data profil pendaftar belum lengkap (jenis kelamin, tempat dan tanggal lahir)",
            )
        })?;
    let nik = non_empty_trimmed(app.nik.as_deref())
        .ok_or_else(|| AppError::bad_request("NIK wajib diisi sebelum pendaftar dapat diproses"))?;

    let parents = app.parents.iter().filter_map(map_parent).collect();
    let address = build_address_payload(app);

    Ok(EnrollStudentPayload {
        application_id: Some(app.id),
        user_id: app.user_id,
        nis: nis.to_owned(),
        nisn: nisn.to_owned(),
        grade_id: Some(grade_id),
        classroom_id,
        profile: EnrollProfilePayload {
            name: app.full_name.trim().to_owned(),
            nik,
            gender,
            birth_place,
            birth_date,
            email: non_empty_trimmed(app.email.as_deref()),
            phone: non_empty_trimmed(app.phone.as_deref()),
            religion_id: app.religion_id,
        },
        parents,
        address,
        child_order: app.child_order,
        sibling_count: app.sibling_count,
        previous_school_name: non_empty_trimmed(app.previous_school_name.as_deref()),
        previous_school_npsn: non_empty_trimmed(app.previous_school_npsn.as_deref()),
        previous_school_address: non_empty_trimmed(app.previous_school_address.as_deref()),
    })
}

#[cfg(test)]
mod tests {
    use jiff::Timestamp;
    use jiff::civil::Date;

    use super::*;
    use crate::platform::student_enrollment::{
        INCOME_RANGE_ABOVE_3M, INCOME_RANGE_BELOW_500K, INCOME_RANGE_BETWEEN_1M_2M,
        INCOME_RANGE_BETWEEN_2M_3M, INCOME_RANGE_BETWEEN_500K_1M, legacy_income_for,
    };
    use crate::shared::enums::{AdmissionStatus, ParentRelation, UserGender};
    use crate::shared::time::date_to_utc_midnight;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    fn sample_dt(y: i16, m: i8, d: i8) -> Result<Timestamp, Box<dyn std::error::Error>> {
        let nd = Date::new(y, m, d)?;
        Ok(date_to_utc_midnight(nd))
    }

    fn sample_parent(
        occ_id: Option<Uuid>,
        edu_id: Option<Uuid>,
        income_id: Option<Uuid>,
        bd: Option<Timestamp>,
    ) -> ApplicationParentDto {
        ApplicationParentDto {
            id: Uuid::new_v4(),
            application_id: Uuid::new_v4(),
            relation: ParentRelation::Father,
            name: "Budi".to_owned(),
            nik: Some("3204010203850001".to_owned()),
            birth_place: Some("Bandung".to_owned()),
            birth_date: bd,
            phone: Some("081234".to_owned()),
            occupation_id: occ_id,
            education_id: edu_id,
            income_range_id: income_id,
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
            created_at: Timestamp::now(),
            updated_at: Timestamp::now(),
        }
    }

    #[expect(
        clippy::too_many_lines,
        reason = "test fixture initializes all fields of ApplicationDetailDto"
    )]
    fn sample_detail(
        postal_code: Option<&str>,
    ) -> Result<ApplicationDetailDto, Box<dyn std::error::Error>> {
        let now = Timestamp::now();
        Ok(ApplicationDetailDto {
            id: Uuid::new_v4(),
            user_id: Uuid::new_v4(),
            wave_id: Uuid::new_v4(),
            registration_number: "G1-0001".to_owned(),
            status: AdmissionStatus::Accepted,
            admission_type: None,
            target_grade_id: Some(Uuid::new_v4()),
            target_grade_level: Some(7),
            nis: Some("262707001".to_owned()),
            full_name: "Ahmad".to_owned(),
            nickname: None,
            gender: Some(UserGender::Male),
            birth_place: Some("Garut".to_owned()),
            birth_date: Some(sample_dt(2013, 5, 10)?),
            nik: Some("3204011005130001".to_owned()),
            nisn: Some("0131234567".to_owned()),
            religion_id: None,
            religion: None,
            phone: Some("081234".to_owned()),
            email: Some("a@b.id".to_owned()),
            child_order: Some(1),
            sibling_count: Some(2),
            street: Some("Jl. Merdeka".to_owned()),
            rt: Some("01".to_owned()),
            rw: Some("02".to_owned()),
            village: Some("Sukamaju".to_owned()),
            district: Some("Tarogong".to_owned()),
            city: Some("Garut".to_owned()),
            province: Some("Jawa Barat".to_owned()),
            postal_code: postal_code.map(str::to_owned),
            province_code: None,
            regency_code: None,
            district_code: None,
            village_code: None,
            hobby: None,
            aspiration: None,
            financing_source_id: None,
            disability_type_id: None,
            special_need_id: None,
            student_residence_id: None,
            travel_distance_id: None,
            travel_time_id: None,
            transportation_id: None,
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
        })
    }

    #[test]
    fn validates_parent_eligibility_and_8_field_address() -> TestResult {
        let occ = Uuid::new_v4();
        let edu = Uuid::new_v4();
        let bd = sample_dt(1985, 3, 2)?;
        assert!(is_eligible_parent(&sample_parent(
            Some(occ),
            Some(edu),
            Some(INCOME_RANGE_BETWEEN_1M_2M),
            Some(bd)
        )));
        assert!(!is_eligible_parent(&sample_parent(
            None,
            Some(edu),
            None,
            Some(bd)
        )));
        assert!(!is_eligible_parent(&sample_parent(
            Some(occ),
            None,
            None,
            None
        )));

        let mut blank_nik = sample_parent(Some(occ), None, None, Some(bd));
        blank_nik.nik = Some("   ".to_owned());
        assert!(!is_eligible_parent(&blank_nik));

        assert!(!has_complete_address(&sample_detail(None)?));
        assert!(!has_complete_address(&sample_detail(Some("   "))?));
        assert!(has_complete_address(&sample_detail(Some("44151"))?));
        Ok(())
    }

    #[test]
    fn maps_all_five_income_ranges_and_builds_enroll_payload() -> TestResult {
        assert_eq!(
            legacy_income_for(Some(INCOME_RANGE_BELOW_500K)),
            Some("BELOW_500K")
        );
        assert_eq!(
            legacy_income_for(Some(INCOME_RANGE_BETWEEN_500K_1M)),
            Some("BETWEEN_500K_1M")
        );
        assert_eq!(
            legacy_income_for(Some(INCOME_RANGE_BETWEEN_1M_2M)),
            Some("BETWEEN_1M_2M")
        );
        assert_eq!(
            legacy_income_for(Some(INCOME_RANGE_BETWEEN_2M_3M)),
            Some("BETWEEN_2M_3M")
        );
        assert_eq!(
            legacy_income_for(Some(INCOME_RANGE_ABOVE_3M)),
            Some("ABOVE_3M")
        );

        let occ = Uuid::new_v4();
        let edu = Uuid::new_v4();
        let bd = sample_dt(1985, 3, 2)?;
        let mut with_parents = sample_detail(Some("44151"))?;
        with_parents.parents = vec![
            sample_parent(Some(occ), Some(edu), Some(INCOME_RANGE_ABOVE_3M), Some(bd)),
            sample_parent(None, None, None, None),
        ];
        let payload = build_enroll_payload(
            &with_parents,
            "262707001",
            "0131234567",
            Uuid::new_v4(),
            None,
        )?;
        assert_eq!(payload.parents.len(), 1);
        assert_eq!(payload.parents[0].education_id, Some(edu));
        assert_eq!(payload.parents[0].income.as_deref(), Some("ABOVE_3M"));
        assert_eq!(
            payload.address.as_ref().map(|a| a.postal_code.as_str()),
            Some("44151")
        );

        let no_zip = sample_detail(None)?;
        let payload_no_zip =
            build_enroll_payload(&no_zip, "262707001", "0131234567", Uuid::new_v4(), None)?;
        assert!(payload_no_zip.address.is_none());
        Ok(())
    }
}
