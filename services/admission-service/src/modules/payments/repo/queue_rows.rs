use platform_core::error::AppError;
use sqlx::FromRow;
use uuid::Uuid;

use crate::modules::bank_accounts::BankAccountRefDto;
use crate::modules::payments::domain::dto::{
    EligibleApplicationDto, InternalPaymentDto, PaymentQueueProofFileDto, PaymentQueueRowDto,
};
use crate::shared::enums::{AdmissionPaymentStatus, AdmissionStatus};
use crate::shared::time::date_to_utc_midnight;

fn bank_account_ref(
    id: Option<Uuid>,
    bank_name: Option<String>,
    account_number: Option<String>,
    account_holder: Option<String>,
) -> Option<BankAccountRefDto> {
    match (id, bank_name, account_number, account_holder) {
        (Some(id), Some(bank_name), Some(account_number), Some(account_holder)) => {
            Some(BankAccountRefDto {
                id,
                bank_name,
                account_number,
                account_holder,
            })
        }
        _ => None,
    }
}

#[derive(Debug, FromRow)]
pub(crate) struct PaymentQueueDbRow {
    pub payment_id: Uuid,
    pub application_id: Uuid,
    pub app_user_id: Uuid,
    pub registration_number: String,
    pub applicant_name: String,
    pub application_status: String,
    pub wave_id: Uuid,
    pub wave_name: String,
    pub amount: i64,
    pub status: String,
    pub note: Option<String>,
    pub bank_name: Option<String>,
    pub sender_account_name: Option<String>,
    pub transfer_date: Option<jiff_sqlx::Date>,
    pub ba_id: Option<Uuid>,
    pub ba_bank_name: Option<String>,
    pub ba_account_number: Option<String>,
    pub ba_account_holder: Option<String>,
    pub f_id: Option<Uuid>,
    pub f_original_name: Option<String>,
    pub f_mime_type: Option<String>,
    pub f_storage_key: Option<String>,
    pub f_uploaded_by_id: Option<Uuid>,
    pub verified_by_id: Option<Uuid>,
    pub verified_at: Option<jiff_sqlx::Timestamp>,
    pub updated_at: jiff_sqlx::Timestamp,
}

impl TryFrom<PaymentQueueDbRow> for PaymentQueueRowDto {
    type Error = AppError;

    fn try_from(r: PaymentQueueDbRow) -> Result<Self, Self::Error> {
        let application_status = r
            .application_status
            .parse::<AdmissionStatus>()
            .map_err(|e| AppError::internal(e.to_string()))?;
        let status = r
            .status
            .parse::<AdmissionPaymentStatus>()
            .map_err(|e| AppError::internal(e.to_string()))?;
        let bank_account = bank_account_ref(
            r.ba_id,
            r.ba_bank_name,
            r.ba_account_number,
            r.ba_account_holder,
        );
        let proof_file = match (r.f_id, r.f_original_name, r.f_mime_type, r.f_storage_key) {
            (Some(id), Some(original_name), Some(mime_type), Some(storage_key)) => {
                Some(PaymentQueueProofFileDto {
                    id,
                    original_name,
                    mime_type,
                    storage_key,
                })
            }
            _ => None,
        };
        let proof_uploaded_by_staff =
            proof_file.is_some() && r.f_uploaded_by_id != Some(r.app_user_id);
        Ok(Self {
            payment_id: r.payment_id,
            application_id: r.application_id,
            registration_number: r.registration_number,
            applicant_name: r.applicant_name,
            application_status,
            wave_id: r.wave_id,
            wave_name: r.wave_name,
            amount: r.amount,
            status,
            note: r.note,
            bank_name: r.bank_name,
            sender_account_name: r.sender_account_name,
            transfer_date: r.transfer_date.map(|d| date_to_utc_midnight(d.to_jiff())),
            bank_account,
            proof_file,
            proof_uploaded_by_staff,
            verified_by_id: r.verified_by_id,
            verified_at: r.verified_at.map(jiff_sqlx::Timestamp::to_jiff),
            updated_at: r.updated_at.to_jiff(),
        })
    }
}

#[derive(Debug, FromRow)]
pub(crate) struct EligibleAppDbRow {
    pub application_id: Uuid,
    pub registration_number: String,
    pub applicant_name: String,
    pub application_status: String,
    pub wave_name: String,
    pub amount: i64,
}

impl TryFrom<EligibleAppDbRow> for EligibleApplicationDto {
    type Error = AppError;

    fn try_from(r: EligibleAppDbRow) -> Result<Self, Self::Error> {
        let application_status = r
            .application_status
            .parse::<AdmissionStatus>()
            .map_err(|e| AppError::internal(e.to_string()))?;
        Ok(Self {
            application_id: r.application_id,
            registration_number: r.registration_number,
            applicant_name: r.applicant_name,
            application_status,
            wave_name: r.wave_name,
            amount: r.amount,
        })
    }
}

#[derive(Debug, FromRow)]
pub struct InternalPaymentDbRow {
    pub payment_id: Uuid,
    pub application_id: Uuid,
    pub registration_number: String,
    pub applicant_name: String,
    pub wave_name: String,
    pub amount: i64,
    pub status: String,
    pub transfer_date: Option<jiff_sqlx::Date>,
    pub verified_at: Option<jiff_sqlx::Timestamp>,
    pub ba_id: Option<Uuid>,
    pub ba_bank_name: Option<String>,
    pub ba_account_number: Option<String>,
    pub ba_account_holder: Option<String>,
}

impl TryFrom<InternalPaymentDbRow> for InternalPaymentDto {
    type Error = AppError;

    fn try_from(r: InternalPaymentDbRow) -> Result<Self, Self::Error> {
        let status = r
            .status
            .parse::<AdmissionPaymentStatus>()
            .map_err(|e| AppError::internal(e.to_string()))?;
        Ok(Self {
            payment_id: r.payment_id,
            application_id: r.application_id,
            registration_number: r.registration_number,
            applicant_name: r.applicant_name,
            wave_name: r.wave_name,
            amount: r.amount,
            status,
            transfer_date: r.transfer_date.map(|d| date_to_utc_midnight(d.to_jiff())),
            verified_at: r.verified_at.map(jiff_sqlx::Timestamp::to_jiff),
            bank_account: bank_account_ref(
                r.ba_id,
                r.ba_bank_name,
                r.ba_account_number,
                r.ba_account_holder,
            ),
        })
    }
}
