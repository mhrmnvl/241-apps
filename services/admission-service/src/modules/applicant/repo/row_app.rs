use platform_core::error::AppError;
use sqlx::FromRow;
use uuid::Uuid;

use crate::modules::applicant::domain::dto_detail::ApplicationDetailDto;
use crate::shared::enums::{AdmissionStatus, AdmissionType};
use crate::shared::time::date_to_utc_midnight;
use platform_core::gender::UserGender;

pub(crate) const APP_SELECT_COLS: &str = "\
    id, user_id, wave_id, registration_number, status, admission_type, target_grade_id, \
    target_grade_level, nis, full_name, nickname, gender, birth_place, birth_date, nik, nisn, \
    religion_id, phone, email, child_order, sibling_count, street, rt, rw, village, district, \
    city, province, postal_code, province_code, regency_code, district_code, village_code, \
    hobby, aspiration, financing_source_id, disability_type_id, special_need_id, \
    student_residence_id, travel_distance_id, travel_time_id, transportation_id, \
    previous_school_name, previous_school_npsn, previous_school_address, graduation_year, \
    submitted_at, revision_note, verified_by_id, verified_at, decided_by_id, decided_at, \
    decision_note, enrolled_student_id, enrolled_at, created_at, updated_at";

#[derive(Debug, FromRow)]
pub(crate) struct AppDbRow {
    pub id: Uuid,
    pub user_id: Uuid,
    pub wave_id: Uuid,
    pub registration_number: String,
    pub status: String,
    pub admission_type: Option<String>,
    pub target_grade_id: Option<Uuid>,
    pub target_grade_level: Option<i32>,
    pub nis: Option<String>,
    pub full_name: String,
    pub nickname: Option<String>,
    pub gender: Option<String>,
    pub birth_place: Option<String>,
    pub birth_date: Option<jiff_sqlx::Date>,
    pub nik: Option<String>,
    pub nisn: Option<String>,
    pub religion_id: Option<Uuid>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub child_order: Option<i32>,
    pub sibling_count: Option<i32>,
    pub street: Option<String>,
    pub rt: Option<String>,
    pub rw: Option<String>,
    pub village: Option<String>,
    pub district: Option<String>,
    pub city: Option<String>,
    pub province: Option<String>,
    pub postal_code: Option<String>,
    pub province_code: Option<String>,
    pub regency_code: Option<String>,
    pub district_code: Option<String>,
    pub village_code: Option<String>,
    pub hobby: Option<String>,
    pub aspiration: Option<String>,
    pub financing_source_id: Option<Uuid>,
    pub disability_type_id: Option<Uuid>,
    pub special_need_id: Option<Uuid>,
    pub student_residence_id: Option<Uuid>,
    pub travel_distance_id: Option<Uuid>,
    pub travel_time_id: Option<Uuid>,
    pub transportation_id: Option<Uuid>,
    pub previous_school_name: Option<String>,
    pub previous_school_npsn: Option<String>,
    pub previous_school_address: Option<String>,
    pub graduation_year: Option<i32>,
    pub submitted_at: Option<jiff_sqlx::Timestamp>,
    pub revision_note: Option<String>,
    pub verified_by_id: Option<Uuid>,
    pub verified_at: Option<jiff_sqlx::Timestamp>,
    pub decided_by_id: Option<Uuid>,
    pub decided_at: Option<jiff_sqlx::Timestamp>,
    pub decision_note: Option<String>,
    pub enrolled_student_id: Option<Uuid>,
    pub enrolled_at: Option<jiff_sqlx::Timestamp>,
    pub created_at: jiff_sqlx::Timestamp,
    pub updated_at: jiff_sqlx::Timestamp,
}

fn parse_row_enums(
    status: &str,
    admission_type: Option<&str>,
    gender: Option<&str>,
) -> Result<(AdmissionStatus, Option<AdmissionType>, Option<UserGender>), AppError> {
    let status = status
        .parse::<AdmissionStatus>()
        .map_err(|e| AppError::internal(e.to_string()))?;
    let admission_type = admission_type
        .map(str::parse::<AdmissionType>)
        .transpose()
        .map_err(|e| AppError::internal(e.to_string()))?;
    let gender = gender
        .map(str::parse::<UserGender>)
        .transpose()
        .map_err(|e| AppError::internal(e.to_string()))?;
    Ok((status, admission_type, gender))
}

#[expect(
    clippy::too_many_lines,
    reason = "pure 57-column database row to DTO field mapping"
)]
pub(crate) fn build_detail_base(r: AppDbRow) -> Result<ApplicationDetailDto, AppError> {
    let (status, admission_type, gender) =
        parse_row_enums(&r.status, r.admission_type.as_deref(), r.gender.as_deref())?;
    Ok(ApplicationDetailDto {
        id: r.id,
        user_id: r.user_id,
        wave_id: r.wave_id,
        registration_number: r.registration_number,
        status,
        admission_type,
        target_grade_id: r.target_grade_id,
        target_grade_level: r.target_grade_level,
        nis: r.nis,
        full_name: r.full_name,
        nickname: r.nickname,
        gender,
        birth_place: r.birth_place,
        birth_date: r.birth_date.map(|d| date_to_utc_midnight(d.to_jiff())),
        nik: r.nik,
        nisn: r.nisn,
        religion_id: r.religion_id,
        religion: None,
        phone: r.phone,
        email: r.email,
        child_order: r.child_order,
        sibling_count: r.sibling_count,
        street: r.street,
        rt: r.rt,
        rw: r.rw,
        village: r.village,
        district: r.district,
        city: r.city,
        province: r.province,
        postal_code: r.postal_code,
        province_code: r.province_code,
        regency_code: r.regency_code,
        district_code: r.district_code,
        village_code: r.village_code,
        hobby: r.hobby,
        aspiration: r.aspiration,
        financing_source_id: r.financing_source_id,
        disability_type_id: r.disability_type_id,
        special_need_id: r.special_need_id,
        student_residence_id: r.student_residence_id,
        travel_distance_id: r.travel_distance_id,
        travel_time_id: r.travel_time_id,
        transportation_id: r.transportation_id,
        previous_school_name: r.previous_school_name,
        previous_school_npsn: r.previous_school_npsn,
        previous_school_address: r.previous_school_address,
        graduation_year: r.graduation_year,
        submitted_at: r.submitted_at.map(jiff_sqlx::Timestamp::to_jiff),
        revision_note: r.revision_note,
        verified_by_id: r.verified_by_id,
        verified_by_name: None,
        verified_at: r.verified_at.map(jiff_sqlx::Timestamp::to_jiff),
        decided_by_id: r.decided_by_id,
        decided_by_name: None,
        decided_at: r.decided_at.map(jiff_sqlx::Timestamp::to_jiff),
        decision_note: r.decision_note,
        enrolled_student_id: r.enrolled_student_id,
        enrolled_at: r.enrolled_at.map(jiff_sqlx::Timestamp::to_jiff),
        created_at: r.created_at.to_jiff(),
        updated_at: r.updated_at.to_jiff(),
        user: None,
        wave: None,
        parents: Vec::new(),
        achievements: Vec::new(),
        scholarships: Vec::new(),
        documents: Vec::new(),
        payment: None,
    })
}
