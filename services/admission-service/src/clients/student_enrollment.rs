use async_trait::async_trait;
use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use service_kit::error::AppError;
use service_kit::service_client::ServiceClient;
use uuid::Uuid;

use service_clients::student::StudentClient;
pub use service_clients::student::{EnrollStudentResult, StudentNis};

use crate::shared::enums::ParentRelation;
use service_kit::gender::UserGender;

pub const INCOME_RANGE_BELOW_500K: Uuid = Uuid::from_u128(0xad78a84c_a83f_4888_bdc6_7a9bf2f408d9);
pub const INCOME_RANGE_BETWEEN_500K_1M: Uuid =
    Uuid::from_u128(0xffc9086f_7df5_40ff_8045_95d194c50e5b);
pub const INCOME_RANGE_BETWEEN_1M_2M: Uuid =
    Uuid::from_u128(0x861993f5_7504_46e8_b888_359c65a4fc6f);
pub const INCOME_RANGE_BETWEEN_2M_3M: Uuid =
    Uuid::from_u128(0x3f2b33e9_269f_4302_9b19_896f634512ce);
pub const INCOME_RANGE_ABOVE_3M: Uuid = Uuid::from_u128(0x53f22a40_5c05_41a3_a083_0ccf4bd4a194);

const LEGACY_INCOME_BY_RANGE_ID: [(Uuid, &str); 5] = [
    (INCOME_RANGE_BELOW_500K, "BELOW_500K"),
    (INCOME_RANGE_BETWEEN_500K_1M, "BETWEEN_500K_1M"),
    (INCOME_RANGE_BETWEEN_1M_2M, "BETWEEN_1M_2M"),
    (INCOME_RANGE_BETWEEN_2M_3M, "BETWEEN_2M_3M"),
    (INCOME_RANGE_ABOVE_3M, "ABOVE_3M"),
];

pub fn legacy_income_for(income_range_id: Option<Uuid>) -> Option<&'static str> {
    let id = income_range_id?;
    LEGACY_INCOME_BY_RANGE_ID
        .iter()
        .find(|(candidate, _)| *candidate == id)
        .map(|(_, label)| *label)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnrollProfilePayload {
    pub name: String,
    pub nik: String,
    pub gender: UserGender,
    pub birth_place: String,
    pub birth_date: Date,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub religion_id: Option<Uuid>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnrollParentPayload {
    pub name: String,
    pub nik: String,
    pub birth_place: String,
    pub birth_date: Date,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    pub occupation_id: Uuid,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub education_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub income: Option<String>,
    pub relation: ParentRelation,
    pub is_primary: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnrollAddressPayload {
    pub street: String,
    pub rt: String,
    pub rw: String,
    pub village: String,
    pub district: String,
    pub city: String,
    pub province: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    pub postal_code: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnrollStudentPayload {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub application_id: Option<Uuid>,
    pub user_id: Uuid,
    pub nis: String,
    pub nisn: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grade_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub classroom_id: Option<Uuid>,
    pub profile: EnrollProfilePayload,
    pub parents: Vec<EnrollParentPayload>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<EnrollAddressPayload>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub child_order: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sibling_count: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub previous_school_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub previous_school_npsn: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub previous_school_address: Option<String>,
}

#[async_trait]
pub trait StudentEnrollmentPort: Send + Sync {
    async fn enroll(
        &self,
        input: &EnrollStudentPayload,
        bearer: &str,
    ) -> Result<EnrollStudentResult, AppError>;
    async fn save_nis(&self, students: &[StudentNis], bearer: &str) -> Result<Vec<Uuid>, AppError>;
}

pub struct HttpStudentEnrollment {
    students: Option<StudentClient>,
}

impl HttpStudentEnrollment {
    pub fn new(client: ServiceClient, base_url: Option<String>) -> Self {
        let base_url = base_url.filter(|url| !url.trim().is_empty());
        Self {
            students: base_url.map(|url| StudentClient::new(client, url.trim())),
        }
    }

    fn students(&self) -> Result<&StudentClient, AppError> {
        self.students
            .as_ref()
            .ok_or_else(|| AppError::service_unavailable("STUDENT_SERVICE_NOT_CONFIGURED"))
    }
}

#[async_trait]
impl StudentEnrollmentPort for HttpStudentEnrollment {
    async fn enroll(
        &self,
        input: &EnrollStudentPayload,
        bearer: &str,
    ) -> Result<EnrollStudentResult, AppError> {
        self.students()?.enroll(input, bearer).await
    }

    async fn save_nis(&self, students: &[StudentNis], bearer: &str) -> Result<Vec<Uuid>, AppError> {
        self.students()?.save_nis(students, bearer).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn maps_all_five_canonical_income_range_ids() -> TestResult {
        let cases = [
            ("ad78a84c-a83f-4888-bdc6-7a9bf2f408d9", "BELOW_500K"),
            ("ffc9086f-7df5-40ff-8045-95d194c50e5b", "BETWEEN_500K_1M"),
            ("861993f5-7504-46e8-b888-359c65a4fc6f", "BETWEEN_1M_2M"),
            ("3f2b33e9-269f-4302-9b19-896f634512ce", "BETWEEN_2M_3M"),
            ("53f22a40-5c05-41a3-a083-0ccf4bd4a194", "ABOVE_3M"),
        ];
        for (raw_id, expected) in cases {
            let id = Uuid::parse_str(raw_id)?;
            assert_eq!(legacy_income_for(Some(id)), Some(expected));
        }
        assert_eq!(legacy_income_for(Some(Uuid::new_v4())), None);
        assert_eq!(legacy_income_for(None), None);
        Ok(())
    }
}
