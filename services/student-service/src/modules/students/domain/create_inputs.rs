use jiff::civil::Date;
use platform_core::error::AppError;
use platform_core::fields::{optional, parse_nik, parse_nisn};
use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;

use super::enums::UserGender;
use super::validation::{
    MAX_BIRTH_PLACE_LEN, MAX_NAME_LEN, MAX_NIS_LEN, ValidatedParentInput, resolve_password,
    resolve_username, validate_address, validate_code_allow_empty, validate_email, validate_phone,
    validate_required_text,
};
use crate::modules::parents::domain::{IncomeRange, ValidatedCreateParent};
use crate::modules::student_parents::domain::ParentRelation;
use crate::platform::account_provisioning::PersonAddressInput;
use crate::shared::date::require_date;

const fn default_parent_relation() -> ParentRelation {
    ParentRelation::Father
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateStudentInput {
    #[serde(default)]
    pub username: Option<String>,
    #[serde(default)]
    pub password: Option<String>,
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
    pub grade_id: Option<Uuid>,
    #[serde(default)]
    pub classroom_id: Option<Uuid>,
    #[serde(default)]
    pub nis: Option<String>,
    #[serde(default)]
    pub nisn: Option<String>,
}

#[derive(Debug, Clone)]
pub(crate) struct ValidatedCreateStudent {
    pub username: String,
    pub password: String,
    pub name: String,
    pub nik: String,
    pub gender: UserGender,
    pub birth_place: String,
    pub birth_date: Date,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub grade_id: Option<Uuid>,
    pub classroom_id: Option<Uuid>,
    pub nis: String,
    pub nisn: String,
}

impl CreateStudentInput {
    pub(crate) fn validate(self) -> Result<ValidatedCreateStudent, AppError> {
        let name = validate_required_text(&self.name, MAX_NAME_LEN, "Nama")?;
        let nis = validate_code_allow_empty(self.nis, MAX_NIS_LEN, "nis")?;
        let nisn = optional(self.nisn.as_deref(), parse_nisn)
            .map_err(|e| e.at("nisn"))?
            .unwrap_or_default();
        let username = resolve_username(self.username, &nis, &name)?;
        Ok(ValidatedCreateStudent {
            password: resolve_password(self.password, &username)?,
            username,
            name,
            nik: parse_nik(&self.nik).map_err(|e| e.at("nik"))?,
            gender: self.gender,
            birth_place: validate_required_text(
                &self.birth_place,
                MAX_BIRTH_PLACE_LEN,
                "Tempat lahir",
            )?,
            birth_date: require_date(&self.birth_date)?,
            email: validate_email(self.email.as_deref(), "email")?,
            phone: validate_phone(self.phone.as_deref(), "phone")?,
            grade_id: self.grade_id,
            classroom_id: self.classroom_id,
            nis,
            nisn,
        })
    }
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ParentWithRelationInput {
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
    #[serde(default = "default_parent_relation")]
    pub relation: ParentRelation,
    #[serde(default)]
    pub is_primary: Option<bool>,
}

impl ParentWithRelationInput {
    pub(crate) fn validate(self) -> Result<ValidatedParentInput, AppError> {
        Ok(ValidatedParentInput {
            person: ValidatedCreateParent {
                name: validate_required_text(&self.name, MAX_NAME_LEN, "parentName")?,
                nik: parse_nik(&self.nik).map_err(|e| e.at("parentNik"))?,
                birth_place: validate_required_text(
                    &self.birth_place,
                    MAX_BIRTH_PLACE_LEN,
                    "parentBirthPlace",
                )?,
                birth_date: require_date(&self.birth_date)?,
                email: validate_email(self.email.as_deref(), "parentEmail")?,
                phone: validate_phone(self.phone.as_deref(), "parentPhone")?,
                occupation_id: self.occupation_id,
                education_id: self.education_id,
                income: self.income,
            },
            relation: self.relation,
            is_primary: self.is_primary.unwrap_or(false),
        })
    }
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateStudentWithRelationsInput {
    #[serde(default)]
    pub username: Option<String>,
    #[serde(default)]
    pub password: Option<String>,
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
    pub grade_id: Option<Uuid>,
    #[serde(default)]
    pub classroom_id: Option<Uuid>,
    #[serde(default)]
    pub nis: Option<String>,
    #[serde(default)]
    pub nisn: Option<String>,
    #[serde(default)]
    pub address: Option<PersonAddressInput>,
    #[serde(default)]
    pub parents: Option<Vec<ParentWithRelationInput>>,
}

#[derive(Debug, Clone)]
pub(crate) struct ValidatedCreateWithRelations {
    pub student: ValidatedCreateStudent,
    pub address: Option<PersonAddressInput>,
    pub parents: Vec<ValidatedParentInput>,
}

impl CreateStudentWithRelationsInput {
    pub(crate) fn validate(self) -> Result<ValidatedCreateWithRelations, AppError> {
        let base = CreateStudentInput {
            username: self.username,
            password: self.password,
            name: self.name,
            nik: self.nik,
            gender: self.gender,
            birth_place: self.birth_place,
            birth_date: self.birth_date,
            email: self.email,
            phone: self.phone,
            grade_id: self.grade_id,
            classroom_id: self.classroom_id,
            nis: self.nis,
            nisn: self.nisn,
        }
        .validate()?;
        let address = self.address.map(validate_address).transpose()?;
        let parents = self
            .parents
            .unwrap_or_default()
            .into_iter()
            .map(ParentWithRelationInput::validate)
            .collect::<Result<Vec<_>, _>>()?;
        Ok(ValidatedCreateWithRelations {
            student: base,
            address,
            parents,
        })
    }
}

#[cfg(test)]
#[test]
fn student_password_uses_resolved_username_and_policy() -> Result<(), Box<dyn std::error::Error>> {
    for password in ["password1234", "laboratory12abc", "abcdefghijk"] {
        let input: CreateStudentInput = serde_json::from_value(serde_json::json!({
            "password": password, "name": "Sample", "nik": "1234567890123456", "gender": "MALE",
            "birthPlace": "Bandung", "birthDate": "2010-01-01", "nis": "12abc"
        }))?;
        assert!(
            matches!(input.validate(), Err(AppError::BadRequest(refusal)) if refusal.code.starts_with("PASSWORD_"))
        );
    }
    Ok(())
}
