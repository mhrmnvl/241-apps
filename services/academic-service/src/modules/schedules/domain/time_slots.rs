use chrono::NaiveTime;
use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

pub(crate) use super::time_slot_types::{
    CreateTimeSlotTypeInput, TimeSlotTypeDto, UpdateTimeSlotTypeInput, ValidatedCreateTimeSlotType,
    ValidatedUpdateTimeSlotType,
};
use super::time_slot_types::{MAX_NAME_CHARS, validate_non_empty};
use crate::shared::time_format::parse_hh_mm;

#[derive(Debug, Clone, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TimeSlotDto {
    pub id: Uuid,
    pub type_id: Uuid,
    pub name: String,
    pub start_time: String,
    pub end_time: String,
    pub order: i32,
    #[serde(rename = "type")]
    pub slot_type: TimeSlotTypeDto,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateTimeSlotInput {
    pub name: String,
    pub start_time: String,
    pub end_time: String,
    pub order: i32,
    pub type_id: Uuid,
}

#[derive(Debug, Clone)]
pub(crate) struct ValidatedCreateTimeSlot {
    pub name: String,
    pub start_time: NaiveTime,
    pub end_time: NaiveTime,
    pub order: i32,
    pub type_id: Uuid,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateTimeSlotInput {
    pub name: Option<String>,
    pub start_time: Option<String>,
    pub end_time: Option<String>,
    pub order: Option<i32>,
    pub type_id: Option<Uuid>,
}

#[derive(Debug, Clone)]
pub(crate) struct ValidatedUpdateTimeSlot {
    pub name: Option<String>,
    pub start_time: Option<NaiveTime>,
    pub end_time: Option<NaiveTime>,
    pub order: Option<i32>,
    pub type_id: Option<Uuid>,
}

fn validate_order(order: i32) -> Result<i32, AppError> {
    if order < 1 {
        return Err(AppError::bad_request("Urutan jam pelajaran minimal 1"));
    }
    Ok(order)
}

pub(crate) fn validate_time_range(start: NaiveTime, end: NaiveTime) -> Result<(), AppError> {
    if end <= start {
        return Err(AppError::bad_request(
            "Waktu selesai harus lebih besar dari waktu mulai",
        ));
    }
    Ok(())
}

impl CreateTimeSlotInput {
    pub(crate) fn validate(self) -> Result<ValidatedCreateTimeSlot, AppError> {
        let name = validate_non_empty(&self.name, MAX_NAME_CHARS, "Nama jam pelajaran")?;
        let start_time = parse_hh_mm(&self.start_time)?;
        let end_time = parse_hh_mm(&self.end_time)?;
        validate_time_range(start_time, end_time)?;
        let order = validate_order(self.order)?;
        Ok(ValidatedCreateTimeSlot {
            name,
            start_time,
            end_time,
            order,
            type_id: self.type_id,
        })
    }
}

impl UpdateTimeSlotInput {
    pub(crate) fn validate(self) -> Result<ValidatedUpdateTimeSlot, AppError> {
        Ok(ValidatedUpdateTimeSlot {
            name: self
                .name
                .as_deref()
                .map(|v| validate_non_empty(v, MAX_NAME_CHARS, "Nama jam pelajaran"))
                .transpose()?,
            start_time: self.start_time.as_deref().map(parse_hh_mm).transpose()?,
            end_time: self.end_time.as_deref().map(parse_hh_mm).transpose()?,
            order: self.order.map(validate_order).transpose()?,
            type_id: self.type_id,
        })
    }
}

#[cfg(test)]
mod tests {
    use http::StatusCode;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn validates_time_slots() -> TestResult {
        let valid = CreateTimeSlotInput {
            name: " Jam 1 ".to_owned(),
            start_time: "07:00".to_owned(),
            end_time: "07:40".to_owned(),
            order: 1,
            type_id: Uuid::new_v4(),
        }
        .validate()?;
        assert_eq!(valid.name, "Jam 1");

        let bad_slot = CreateTimeSlotInput {
            name: "Jam 1".to_owned(),
            start_time: "08:00".to_owned(),
            end_time: "08:00".to_owned(),
            order: 1,
            type_id: Uuid::new_v4(),
        }
        .validate();
        assert_eq!(
            bad_slot.err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );
        Ok(())
    }
}
