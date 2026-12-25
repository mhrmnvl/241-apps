use platform_core::error::AppError;
use sqlx::FromRow;
use uuid::Uuid;

use super::row_children::file_summary;
use crate::modules::applicant::domain::dto_parts::{AdmissionDocumentDto, AdmissionPaymentDto};
use crate::modules::bank_accounts::BankAccountRefDto;
use crate::modules::document_types::DocumentTypeSummaryDto;
use crate::shared::enums::{
    AdmissionDocumentRequirement, AdmissionDocumentStatus, AdmissionPaymentStatus,
};
use crate::shared::time::date_to_utc_midnight;

#[derive(Debug, FromRow)]
pub struct DocumentDbRow {
    pub id: Uuid,
    pub application_id: Uuid,
    pub document_type_id: Uuid,
    pub file_id: Uuid,
    pub status: String,
    pub note: Option<String>,
    pub verified_by_id: Option<Uuid>,
    pub verified_at: Option<jiff_sqlx::Timestamp>,
    pub dt_id: Uuid,
    pub dt_code: String,
    pub dt_name: String,
    pub dt_is_required: bool,
    pub dt_requirement: String,
    pub dt_late_due_months: Option<i32>,
    pub dt_sort_order: i32,
    pub dt_is_active: bool,
    pub f_id: Option<Uuid>,
    pub f_filename: Option<String>,
    pub f_original_name: Option<String>,
    pub f_mime_type: Option<String>,
    pub f_size_bytes: Option<i32>,
    pub f_storage_key: Option<String>,
}

impl TryFrom<DocumentDbRow> for AdmissionDocumentDto {
    type Error = AppError;

    fn try_from(r: DocumentDbRow) -> Result<Self, Self::Error> {
        let status = r
            .status
            .parse::<AdmissionDocumentStatus>()
            .map_err(|e| AppError::internal(e.to_string()))?;
        let requirement = r
            .dt_requirement
            .parse::<AdmissionDocumentRequirement>()
            .map_err(|e| AppError::internal(e.to_string()))?;
        let file = file_summary(
            r.f_id,
            r.f_filename,
            r.f_original_name,
            r.f_mime_type,
            r.f_size_bytes,
            r.f_storage_key,
        );
        Ok(Self {
            id: r.id,
            application_id: r.application_id,
            document_type_id: r.document_type_id,
            file_id: Some(r.file_id),
            status,
            note: r.note,
            verified_by_id: r.verified_by_id,
            verified_by_name: None,
            verified_at: r.verified_at.map(jiff_sqlx::Timestamp::to_jiff),
            document_type: DocumentTypeSummaryDto {
                id: r.dt_id,
                code: r.dt_code,
                name: r.dt_name,
                is_required: r.dt_is_required,
                requirement,
                late_due_months: r.dt_late_due_months,
                sort_order: r.dt_sort_order,
                is_active: r.dt_is_active,
            },
            file,
        })
    }
}

#[derive(Debug, FromRow)]
pub struct PaymentDbRow {
    pub id: Uuid,
    pub application_id: Uuid,
    pub amount: i64,
    pub status: String,
    pub proof_file_id: Option<Uuid>,
    pub bank_account_id: Option<Uuid>,
    pub note: Option<String>,
    pub bank_name: Option<String>,
    pub sender_account_name: Option<String>,
    pub transfer_date: Option<jiff_sqlx::Date>,
    pub created_at: jiff_sqlx::Timestamp,
    pub updated_at: jiff_sqlx::Timestamp,
    pub verified_by_id: Option<Uuid>,
    pub verified_at: Option<jiff_sqlx::Timestamp>,
    pub ba_id: Option<Uuid>,
    pub ba_bank_name: Option<String>,
    pub ba_account_number: Option<String>,
    pub ba_account_holder: Option<String>,
    pub f_id: Option<Uuid>,
    pub f_filename: Option<String>,
    pub f_original_name: Option<String>,
    pub f_mime_type: Option<String>,
    pub f_size_bytes: Option<i32>,
    pub f_storage_key: Option<String>,
}

impl TryFrom<PaymentDbRow> for AdmissionPaymentDto {
    type Error = AppError;

    fn try_from(r: PaymentDbRow) -> Result<Self, Self::Error> {
        let status = r
            .status
            .parse::<AdmissionPaymentStatus>()
            .map_err(|e| AppError::internal(e.to_string()))?;
        let bank_account = match (
            r.ba_id,
            r.ba_bank_name,
            r.ba_account_number,
            r.ba_account_holder,
        ) {
            (Some(id), Some(bank_name), Some(account_number), Some(account_holder)) => {
                Some(BankAccountRefDto {
                    id,
                    bank_name,
                    account_number,
                    account_holder,
                })
            }
            _ => None,
        };
        let proof_file = file_summary(
            r.f_id,
            r.f_filename,
            r.f_original_name,
            r.f_mime_type,
            r.f_size_bytes,
            r.f_storage_key,
        );
        Ok(Self {
            id: r.id,
            application_id: r.application_id,
            amount: r.amount,
            status,
            proof_file_id: r.proof_file_id,
            bank_account_id: r.bank_account_id,
            bank_account,
            proof_file,
            note: r.note,
            bank_name: r.bank_name,
            sender_account_name: r.sender_account_name,
            transfer_date: r.transfer_date.map(|d| date_to_utc_midnight(d.to_jiff())),
            created_at: r.created_at.to_jiff(),
            updated_at: r.updated_at.to_jiff(),
            verified_by_id: r.verified_by_id,
            verified_by_name: None,
            verified_at: r.verified_at.map(jiff_sqlx::Timestamp::to_jiff),
        })
    }
}
