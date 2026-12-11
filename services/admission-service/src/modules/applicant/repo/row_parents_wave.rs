use platform_core::error::AppError;
use sqlx::FromRow;
use uuid::Uuid;

use crate::modules::applicant::domain::dto_parts::{ApplicationParentDto, ApplicationWaveDto};
use crate::shared::enums::ParentRelation;
use crate::shared::time::date_to_utc_midnight;

#[derive(Debug, FromRow)]
pub struct WaveDbRow {
    pub id: Uuid,
    pub academic_year_id: Uuid,
    pub code: String,
    pub name: String,
    pub start_date: jiff_sqlx::Date,
    pub end_date: jiff_sqlx::Date,
    pub quota: i32,
    pub registration_fee: i64,
    pub description: Option<String>,
    pub is_active: bool,
    pub last_registration_seq: i32,
    pub created_at: jiff_sqlx::Timestamp,
    pub updated_at: jiff_sqlx::Timestamp,
}

impl From<WaveDbRow> for ApplicationWaveDto {
    fn from(r: WaveDbRow) -> Self {
        Self {
            id: r.id,
            academic_year_id: r.academic_year_id,
            code: r.code,
            name: r.name,
            start_date: date_to_utc_midnight(r.start_date.to_jiff()),
            end_date: date_to_utc_midnight(r.end_date.to_jiff()),
            quota: r.quota,
            registration_fee: r.registration_fee,
            description: r.description,
            is_active: r.is_active,
            last_registration_seq: r.last_registration_seq,
            created_at: r.created_at.to_jiff(),
            updated_at: r.updated_at.to_jiff(),
            academic_year: None,
        }
    }
}

#[derive(Debug, FromRow)]
pub struct ParentDbRow {
    pub id: Uuid,
    pub application_id: Uuid,
    pub relation: String,
    pub name: String,
    pub nik: Option<String>,
    pub birth_place: Option<String>,
    pub birth_date: Option<jiff_sqlx::Date>,
    pub phone: Option<String>,
    pub occupation_id: Option<Uuid>,
    pub education_id: Option<Uuid>,
    pub income_range_id: Option<Uuid>,
    pub life_status_id: Option<Uuid>,
    pub domicile_id: Option<Uuid>,
    pub residence_id: Option<Uuid>,
    pub same_address_as_student: bool,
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
    pub is_primary: bool,
    pub created_at: jiff_sqlx::Timestamp,
    pub updated_at: jiff_sqlx::Timestamp,
}

impl TryFrom<ParentDbRow> for ApplicationParentDto {
    type Error = AppError;

    fn try_from(r: ParentDbRow) -> Result<Self, Self::Error> {
        let relation = r
            .relation
            .parse::<ParentRelation>()
            .map_err(|e| AppError::internal(e.to_string()))?;
        Ok(Self {
            id: r.id,
            application_id: r.application_id,
            relation,
            name: r.name,
            nik: r.nik,
            birth_place: r.birth_place,
            birth_date: r.birth_date.map(|d| date_to_utc_midnight(d.to_jiff())),
            phone: r.phone,
            occupation_id: r.occupation_id,
            education_id: r.education_id,
            income_range_id: r.income_range_id,
            life_status_id: r.life_status_id,
            domicile_id: r.domicile_id,
            residence_id: r.residence_id,
            same_address_as_student: r.same_address_as_student,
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
            is_primary: r.is_primary,
            occupation: None,
            education: None,
            created_at: r.created_at.to_jiff(),
            updated_at: r.updated_at.to_jiff(),
        })
    }
}
