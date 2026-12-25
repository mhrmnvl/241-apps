use platform_core::error::AppError;
use sqlx::PgExecutor;
use uuid::Uuid;

use super::row_children::{AchievementDbRow, ScholarshipDbRow};
use super::row_doc_payment::{DocumentDbRow, PaymentDbRow};
use super::row_parents_wave::{ParentDbRow, WaveDbRow};
use crate::modules::applicant::domain::dto_parts::{
    AdmissionDocumentDto, AdmissionPaymentDto, ApplicationAchievementDto, ApplicationParentDto,
    ApplicationScholarshipDto, ApplicationWaveDto,
};

pub(crate) async fn load_wave<'e, E>(
    executor: E,
    wave_id: Uuid,
) -> Result<Option<ApplicationWaveDto>, AppError>
where
    E: PgExecutor<'e>,
{
    let row: Option<WaveDbRow> = sqlx::query_as(
        "SELECT id, academic_year_id, code, name, start_date, end_date, quota, registration_fee, \
                description, is_active, last_registration_seq, created_at, updated_at \
         FROM admission_waves WHERE id = $1",
    )
    .bind(wave_id)
    .fetch_optional(executor)
    .await?;
    Ok(row.map(ApplicationWaveDto::from))
}

pub(crate) async fn load_parents<'e, E>(
    executor: E,
    application_id: Uuid,
) -> Result<Vec<ApplicationParentDto>, AppError>
where
    E: PgExecutor<'e>,
{
    let rows: Vec<ParentDbRow> = sqlx::query_as(
        "SELECT id, application_id, relation, name, nik, birth_place, birth_date, phone, \
                occupation_id, education_id, income_range_id, life_status_id, domicile_id, \
                residence_id, same_address_as_student, street, rt, rw, village, district, city, \
                province, postal_code, province_code, regency_code, district_code, village_code, \
                is_primary, created_at, updated_at \
         FROM admission_application_parents WHERE application_id = $1 ORDER BY relation ASC",
    )
    .bind(application_id)
    .fetch_all(executor)
    .await?;
    rows.into_iter()
        .map(ApplicationParentDto::try_from)
        .collect()
}

pub(crate) async fn load_achievements<'e, E>(
    executor: E,
    application_id: Uuid,
) -> Result<Vec<ApplicationAchievementDto>, AppError>
where
    E: PgExecutor<'e>,
{
    let rows: Vec<AchievementDbRow> = sqlx::query_as(
        "SELECT a.id, a.sort_order, a.year, a.competition_name, a.competition_field_id, \
                a.organizer, a.competition_level_id, a.rank, a.file_id, \
                f.id AS f_id, f.filename AS f_filename, f.original_name AS f_original_name, \
                f.mime_type AS f_mime_type, f.size_bytes AS f_size_bytes, f.storage_key AS f_storage_key \
         FROM admission_achievements a \
         LEFT JOIN files f ON f.id = a.file_id AND f.deleted_at IS NULL \
         WHERE a.application_id = $1 ORDER BY a.sort_order ASC, a.id ASC",
    )
    .bind(application_id)
    .fetch_all(executor)
    .await?;
    Ok(rows
        .into_iter()
        .map(ApplicationAchievementDto::from)
        .collect())
}

pub(crate) async fn load_scholarships<'e, E>(
    executor: E,
    application_id: Uuid,
) -> Result<Vec<ApplicationScholarshipDto>, AppError>
where
    E: PgExecutor<'e>,
{
    let rows: Vec<ScholarshipDbRow> = sqlx::query_as(
        "SELECT s.id, s.sort_order, s.year, s.category_id, s.scholarship_name, s.provider_name, \
                s.provider_type_id, s.duration, s.kip_number, s.amount, s.file_id, \
                f.id AS f_id, f.filename AS f_filename, f.original_name AS f_original_name, \
                f.mime_type AS f_mime_type, f.size_bytes AS f_size_bytes, f.storage_key AS f_storage_key \
         FROM admission_scholarships s \
         LEFT JOIN files f ON f.id = s.file_id AND f.deleted_at IS NULL \
         WHERE s.application_id = $1 ORDER BY s.sort_order ASC, s.id ASC",
    )
    .bind(application_id)
    .fetch_all(executor)
    .await?;
    Ok(rows
        .into_iter()
        .map(ApplicationScholarshipDto::from)
        .collect())
}

const DOC_SELECT: &str = "\
    SELECT d.id, d.application_id, d.document_type_id, d.file_id, d.status, d.note, \
           d.verified_by_id, d.verified_at, \
           dt.id AS dt_id, dt.code AS dt_code, dt.name AS dt_name, dt.is_required AS dt_is_required, \
           dt.requirement AS dt_requirement, dt.late_due_months AS dt_late_due_months, \
           dt.sort_order AS dt_sort_order, dt.is_active AS dt_is_active, \
           f.id AS f_id, f.filename AS f_filename, f.original_name AS f_original_name, \
           f.mime_type AS f_mime_type, f.size_bytes AS f_size_bytes, f.storage_key AS f_storage_key \
    FROM admission_documents d \
    JOIN admission_document_types dt ON dt.id = d.document_type_id \
    LEFT JOIN files f ON f.id = d.file_id AND f.deleted_at IS NULL";

pub(crate) async fn load_documents<'e, E>(
    executor: E,
    application_id: Uuid,
) -> Result<Vec<AdmissionDocumentDto>, AppError>
where
    E: PgExecutor<'e>,
{
    let sql =
        format!("{DOC_SELECT} WHERE d.application_id = $1 ORDER BY dt.sort_order ASC, d.id ASC");
    let rows: Vec<DocumentDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(application_id)
        .fetch_all(executor)
        .await?;
    rows.into_iter()
        .map(AdmissionDocumentDto::try_from)
        .collect()
}

pub(crate) async fn load_document_by_id<'e, E>(
    executor: E,
    document_id: Uuid,
) -> Result<AdmissionDocumentDto, AppError>
where
    E: PgExecutor<'e>,
{
    let sql = format!("{DOC_SELECT} WHERE d.id = $1");
    let row: DocumentDbRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(document_id)
        .fetch_one(executor)
        .await?;
    AdmissionDocumentDto::try_from(row)
}

const PAY_SELECT: &str = "\
    SELECT p.id, p.application_id, p.amount, p.status, p.proof_file_id, p.bank_account_id, \
           p.note, p.bank_name, p.sender_account_name, p.transfer_date, p.created_at, p.updated_at, \
           p.verified_by_id, p.verified_at, \
           ba.id AS ba_id, ba.bank_name AS ba_bank_name, ba.account_number AS ba_account_number, \
           ba.account_holder AS ba_account_holder, \
           f.id AS f_id, f.filename AS f_filename, f.original_name AS f_original_name, \
           f.mime_type AS f_mime_type, f.size_bytes AS f_size_bytes, f.storage_key AS f_storage_key \
    FROM admission_payments p \
    LEFT JOIN admission_bank_accounts ba ON ba.id = p.bank_account_id \
    LEFT JOIN files f ON f.id = p.proof_file_id AND f.deleted_at IS NULL";

pub(crate) async fn load_payment_by_app<'e, E>(
    executor: E,
    application_id: Uuid,
) -> Result<Option<AdmissionPaymentDto>, AppError>
where
    E: PgExecutor<'e>,
{
    let sql = format!("{PAY_SELECT} WHERE p.application_id = $1");
    let row: Option<PaymentDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(application_id)
        .fetch_optional(executor)
        .await?;
    row.map(AdmissionPaymentDto::try_from).transpose()
}

pub(crate) async fn load_payment_by_id<'e, E>(
    executor: E,
    payment_id: Uuid,
) -> Result<AdmissionPaymentDto, AppError>
where
    E: PgExecutor<'e>,
{
    let sql = format!("{PAY_SELECT} WHERE p.id = $1");
    let row: PaymentDbRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(payment_id)
        .fetch_one(executor)
        .await?;
    AdmissionPaymentDto::try_from(row)
}
