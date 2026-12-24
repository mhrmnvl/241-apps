use jiff::civil::Date;
use platform_core::error::AppError;
use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;

use super::enums::UserGender;
use super::validation::{
    MAX_BIRTH_PLACE_LEN, MAX_EMAIL_LEN, MAX_NAME_LEN, MAX_NIK_LEN, MAX_NIS_LEN, MAX_PHONE_LEN,
    MAX_PREV_SCHOOL_ADDR_LEN, MAX_PREV_SCHOOL_NAME_LEN, MAX_PREV_SCHOOL_NPSN_LEN,
    ValidatedParentInput, validate_address, validate_optional_range, validate_optional_text,
    validate_required_text,
};
use crate::modules::parents::domain::{IncomeRange, ValidatedCreateParent};
use crate::modules::student_parents::domain::ParentRelation;
use crate::platform::account_provisioning::PersonAddressInput;
use crate::shared::date::require_date;

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct EnrollProfileInput {
    pub name: String,
    pub nik: String,
    pub gender: UserGender,
    pub birth_place: String,
    pub birth_date: String,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub phone: Option<String>,
    #[serde(default)]
    pub religion_id: Option<Uuid>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct EnrollParentInput {
    pub name: String,
    pub nik: String,
    pub birth_place: String,
    pub birth_date: String,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub phone: Option<String>,
    pub occupation_id: Uuid,
    #[serde(default)]
    pub education_id: Option<Uuid>,
    #[serde(default)]
    pub income: Option<IncomeRange>,
    pub relation: ParentRelation,
    #[serde(default)]
    pub is_primary: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct EnrollExistingAccountInput {
    #[serde(default)]
    pub application_id: Option<Uuid>,
    pub user_id: Uuid,
    pub nis: String,
    pub nisn: String,
    #[serde(default)]
    pub grade_id: Option<Uuid>,
    #[serde(default)]
    pub classroom_id: Option<Uuid>,
    pub profile: EnrollProfileInput,
    #[serde(default)]
    pub parents: Option<Vec<EnrollParentInput>>,
    #[serde(default)]
    pub address: Option<PersonAddressInput>,
    #[serde(default)]
    pub child_order: Option<i32>,
    #[serde(default)]
    pub sibling_count: Option<i32>,
    #[serde(default)]
    pub previous_school_name: Option<String>,
    #[serde(default)]
    pub previous_school_npsn: Option<String>,
    #[serde(default)]
    pub previous_school_address: Option<String>,
}

#[derive(Debug, Clone)]
pub(crate) struct ValidatedEnrollProfile {
    pub name: String,
    pub nik: String,
    pub gender: UserGender,
    pub birth_place: String,
    pub birth_date: Date,
    pub email: Option<String>,
    pub phone: Option<String>,
}

#[derive(Debug, Clone)]
pub(crate) struct ValidatedEnrollStudent {
    pub application_id: Option<Uuid>,
    pub user_id: Uuid,
    pub nis: String,
    pub nisn: String,
    pub grade_id: Option<Uuid>,
    pub classroom_id: Option<Uuid>,
    pub profile: ValidatedEnrollProfile,
    pub parents: Vec<ValidatedParentInput>,
    pub address: Option<PersonAddressInput>,
    pub child_order: Option<i32>,
    pub sibling_count: Option<i32>,
    pub previous_school_name: Option<String>,
    pub previous_school_npsn: Option<String>,
    pub previous_school_address: Option<String>,
}

impl EnrollProfileInput {
    fn validate(self) -> Result<ValidatedEnrollProfile, AppError> {
        let _ = self.religion_id;
        Ok(ValidatedEnrollProfile {
            name: validate_required_text(&self.name, MAX_NAME_LEN, "Nama")?,
            nik: validate_required_text(&self.nik, MAX_NIK_LEN, "nik")?,
            gender: self.gender,
            birth_place: validate_required_text(
                &self.birth_place,
                MAX_BIRTH_PLACE_LEN,
                "Tempat lahir",
            )?,
            birth_date: require_date(&self.birth_date)?,
            email: validate_optional_text(self.email, MAX_EMAIL_LEN, "Email")?,
            phone: validate_optional_text(self.phone, MAX_PHONE_LEN, "phone")?,
        })
    }
}

impl EnrollParentInput {
    fn validate(self) -> Result<ValidatedParentInput, AppError> {
        Ok(ValidatedParentInput {
            person: ValidatedCreateParent {
                name: validate_required_text(&self.name, MAX_NAME_LEN, "parentName")?,
                nik: validate_required_text(&self.nik, MAX_NIK_LEN, "parentNik")?,
                birth_place: validate_required_text(
                    &self.birth_place,
                    MAX_BIRTH_PLACE_LEN,
                    "parentBirthPlace",
                )?,
                birth_date: require_date(&self.birth_date)?,
                email: validate_optional_text(self.email, MAX_EMAIL_LEN, "parentEmail")?,
                phone: validate_optional_text(self.phone, MAX_PHONE_LEN, "parentPhone")?,
                occupation_id: self.occupation_id,
                education_id: self.education_id,
                income: self.income,
            },
            relation: self.relation,
            is_primary: self.is_primary.unwrap_or(false),
        })
    }
}

impl EnrollExistingAccountInput {
    pub(crate) fn validate(self) -> Result<ValidatedEnrollStudent, AppError> {
        let parents = self
            .parents
            .unwrap_or_default()
            .into_iter()
            .map(EnrollParentInput::validate)
            .collect::<Result<Vec<_>, _>>()?;
        Ok(ValidatedEnrollStudent {
            application_id: self.application_id,
            user_id: self.user_id,
            nis: validate_required_text(&self.nis, MAX_NIS_LEN, "nis")?,
            nisn: validate_required_text(&self.nisn, MAX_NIS_LEN, "nisn")?,
            grade_id: self.grade_id,
            classroom_id: self.classroom_id,
            profile: self.profile.validate()?,
            parents,
            address: self.address.map(validate_address).transpose()?,
            child_order: validate_optional_range(self.child_order, 1, 30, "childOrder")?,
            sibling_count: validate_optional_range(self.sibling_count, 0, 30, "siblingCount")?,
            previous_school_name: validate_optional_text(
                self.previous_school_name,
                MAX_PREV_SCHOOL_NAME_LEN,
                "previousSchoolName",
            )?,
            previous_school_npsn: validate_optional_text(
                self.previous_school_npsn,
                MAX_PREV_SCHOOL_NPSN_LEN,
                "previousSchoolNpsn",
            )?,
            previous_school_address: validate_optional_text(
                self.previous_school_address,
                MAX_PREV_SCHOOL_ADDR_LEN,
                "previousSchoolAddress",
            )?,
        })
    }
}
