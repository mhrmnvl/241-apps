use platform_core::error::AppError;
use sqlx::FromRow;
use uuid::Uuid;

use crate::modules::applications::domain::dto_summary::{
    ApplicationSummaryCountDto, ApplicationSummaryDto, ApplicationSummaryPaymentDto,
    ApplicationSummaryWaveDto, InternalApplicationDto,
};
use crate::modules::document_types::DocumentTypeSummaryDto;
use crate::shared::enums::{AdmissionDocumentRequirement, AdmissionPaymentStatus, AdmissionStatus};
use crate::shared::time::date_to_utc_midnight;
use platform_core::gender::UserGender;

#[derive(Debug, FromRow)]
pub(crate) struct AppSummaryDbRow {
    pub id: Uuid,
    pub user_id: Uuid,
    pub wave_id: Uuid,
    pub registration_number: String,
    pub status: String,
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
    pub wave_name: String,
    pub wave_code: String,
    pub payment_status: Option<String>,
    pub doc_count: i64,
}

#[expect(
    clippy::too_many_lines,
    reason = "pure 44-column database row to summary DTO mapping"
)]
impl TryFrom<AppSummaryDbRow> for ApplicationSummaryDto {
    type Error = AppError;

    fn try_from(r: AppSummaryDbRow) -> Result<Self, Self::Error> {
        let status = r
            .status
            .parse::<AdmissionStatus>()
            .map_err(|e| AppError::internal(e.to_string()))?;
        let gender = r
            .gender
            .as_deref()
            .map(str::parse::<UserGender>)
            .transpose()
            .map_err(|e| AppError::internal(e.to_string()))?;
        let payment = r
            .payment_status
            .as_deref()
            .map(str::parse::<AdmissionPaymentStatus>)
            .transpose()
            .map_err(|e| AppError::internal(e.to_string()))?
            .map(|status| ApplicationSummaryPaymentDto { status });

        Ok(Self {
            id: r.id,
            user_id: r.user_id,
            wave_id: r.wave_id,
            registration_number: r.registration_number,
            status,
            full_name: r.full_name,
            nickname: r.nickname,
            gender,
            birth_place: r.birth_place,
            birth_date: r.birth_date.map(|d| date_to_utc_midnight(d.to_jiff())),
            nik: r.nik,
            nisn: r.nisn,
            religion_id: r.religion_id,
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
            previous_school_name: r.previous_school_name,
            previous_school_npsn: r.previous_school_npsn,
            previous_school_address: r.previous_school_address,
            graduation_year: r.graduation_year,
            submitted_at: r.submitted_at.map(jiff_sqlx::Timestamp::to_jiff),
            revision_note: r.revision_note,
            verified_by_id: r.verified_by_id,
            verified_at: r.verified_at.map(jiff_sqlx::Timestamp::to_jiff),
            decided_by_id: r.decided_by_id,
            decided_at: r.decided_at.map(jiff_sqlx::Timestamp::to_jiff),
            decision_note: r.decision_note,
            enrolled_student_id: r.enrolled_student_id,
            enrolled_at: r.enrolled_at.map(jiff_sqlx::Timestamp::to_jiff),
            created_at: r.created_at.to_jiff(),
            updated_at: r.updated_at.to_jiff(),
            wave: ApplicationSummaryWaveDto {
                id: r.wave_id,
                name: r.wave_name,
                code: r.wave_code,
            },
            payment,
            count: ApplicationSummaryCountDto {
                documents: r.doc_count,
            },
        })
    }
}

#[derive(Debug, FromRow)]
pub struct InternalAppDbRow {
    pub id: Uuid,
    pub user_id: Uuid,
    pub registration_number: String,
    pub full_name: String,
    pub status: String,
    pub wave_id: Uuid,
    pub wave_name: String,
    pub target_grade_id: Option<Uuid>,
}

impl TryFrom<InternalAppDbRow> for InternalApplicationDto {
    type Error = AppError;

    fn try_from(r: InternalAppDbRow) -> Result<Self, Self::Error> {
        let status = r
            .status
            .parse::<AdmissionStatus>()
            .map_err(|e| AppError::internal(e.to_string()))?;
        Ok(Self {
            id: r.id,
            user_id: r.user_id,
            registration_number: r.registration_number,
            full_name: r.full_name,
            status,
            wave_id: r.wave_id,
            wave_name: Some(r.wave_name),
            target_grade_id: r.target_grade_id,
        })
    }
}

#[derive(Debug, FromRow)]
pub struct DocTypeSummaryDbRow {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub is_required: bool,
    pub requirement: String,
    pub late_due_months: Option<i32>,
    pub sort_order: i32,
    pub is_active: bool,
}

impl TryFrom<DocTypeSummaryDbRow> for DocumentTypeSummaryDto {
    type Error = AppError;

    fn try_from(r: DocTypeSummaryDbRow) -> Result<Self, Self::Error> {
        let requirement = r
            .requirement
            .parse::<AdmissionDocumentRequirement>()
            .map_err(|e| AppError::internal(e.to_string()))?;
        Ok(Self {
            id: r.id,
            code: r.code,
            name: r.name,
            is_required: r.is_required,
            requirement,
            late_due_months: r.late_due_months,
            sort_order: r.sort_order,
            is_active: r.is_active,
        })
    }
}
