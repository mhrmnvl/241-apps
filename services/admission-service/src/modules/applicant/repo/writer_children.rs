use platform_core::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use super::models::{ParentDbInput, SharedParentAddress};
use crate::modules::applicant::domain::dto_request::{
    UpdateApplicationAchievementRequest, UpdateApplicationScholarshipRequest,
};

pub async fn replace_parents_tx(
    tx: &mut Transaction<'_, Postgres>,
    application_id: Uuid,
    parents: &[ParentDbInput],
) -> Result<(), AppError> {
    sqlx::query("DELETE FROM admission_application_parents WHERE application_id = $1")
        .bind(application_id)
        .execute(&mut **tx)
        .await?;
    for p in parents {
        sqlx::query(
            "INSERT INTO admission_application_parents \
                (id, application_id, relation, name, nik, birth_place, birth_date, phone, \
                 occupation_id, education_id, income_range_id, life_status_id, domicile_id, \
                 residence_id, same_address_as_student, street, rt, rw, village, district, city, \
                 province, postal_code, province_code, regency_code, district_code, village_code, is_primary) \
             VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16,$17,$18,$19,$20,$21,$22,$23,$24,$25,$26,$27,$28)",
        )
        .bind(Uuid::new_v4())
        .bind(application_id)
        .bind(p.relation.as_str())
        .bind(&p.name)
        .bind(p.nik.as_deref())
        .bind(p.birth_place.as_deref())
        .bind(p.birth_date)
        .bind(p.phone.as_deref())
        .bind(p.occupation_id)
        .bind(p.education_id)
        .bind(p.income_range_id)
        .bind(p.life_status_id)
        .bind(p.domicile_id)
        .bind(p.residence_id)
        .bind(p.same_address_as_student)
        .bind(p.street.as_deref())
        .bind(p.rt.as_deref())
        .bind(p.rw.as_deref())
        .bind(p.region.village.as_deref())
        .bind(p.region.district.as_deref())
        .bind(p.region.city.as_deref())
        .bind(p.region.province.as_deref())
        .bind(p.postal_code.as_deref())
        .bind(p.region.province_code.as_deref())
        .bind(p.region.regency_code.as_deref())
        .bind(p.region.district_code.as_deref())
        .bind(p.region.village_code.as_deref())
        .bind(p.is_primary)
        .execute(&mut **tx)
        .await?;
    }
    Ok(())
}

pub async fn propagate_shared_address_tx(
    tx: &mut Transaction<'_, Postgres>,
    application_id: Uuid,
    shared: &SharedParentAddress,
) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE admission_application_parents \
         SET street = $2, rt = $3, rw = $4, postal_code = $5, \
             province_code = $6, regency_code = $7, district_code = $8, village_code = $9, \
             province = $10, city = $11, district = $12, village = $13, updated_at = NOW() \
         WHERE application_id = $1 AND same_address_as_student = true",
    )
    .bind(application_id)
    .bind(shared.street.as_deref())
    .bind(shared.rt.as_deref())
    .bind(shared.rw.as_deref())
    .bind(shared.postal_code.as_deref())
    .bind(shared.region.province_code.as_deref())
    .bind(shared.region.regency_code.as_deref())
    .bind(shared.region.district_code.as_deref())
    .bind(shared.region.village_code.as_deref())
    .bind(shared.region.province.as_deref())
    .bind(shared.region.city.as_deref())
    .bind(shared.region.district.as_deref())
    .bind(shared.region.village.as_deref())
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub async fn replace_achievements_tx(
    tx: &mut Transaction<'_, Postgres>,
    application_id: Uuid,
    rows: &[UpdateApplicationAchievementRequest],
) -> Result<(), AppError> {
    sqlx::query("DELETE FROM admission_achievements WHERE application_id = $1")
        .bind(application_id)
        .execute(&mut **tx)
        .await?;
    for (idx, row) in rows.iter().enumerate() {
        let sort_order = i32::try_from(idx).unwrap_or(i32::MAX);
        sqlx::query(
            "INSERT INTO admission_achievements \
                (id, application_id, sort_order, year, competition_name, competition_field_id, \
                 organizer, competition_level_id, rank, file_id) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
        )
        .bind(Uuid::new_v4())
        .bind(application_id)
        .bind(sort_order)
        .bind(row.year)
        .bind(row.competition_name.trim())
        .bind(row.competition_field_id)
        .bind(row.organizer.as_deref())
        .bind(row.competition_level_id)
        .bind(row.rank.trim())
        .bind(row.file_id)
        .execute(&mut **tx)
        .await?;
    }
    Ok(())
}

pub async fn replace_scholarships_tx(
    tx: &mut Transaction<'_, Postgres>,
    application_id: Uuid,
    rows: &[UpdateApplicationScholarshipRequest],
) -> Result<(), AppError> {
    sqlx::query("DELETE FROM admission_scholarships WHERE application_id = $1")
        .bind(application_id)
        .execute(&mut **tx)
        .await?;
    for (idx, row) in rows.iter().enumerate() {
        let sort_order = i32::try_from(idx).unwrap_or(i32::MAX);
        sqlx::query(
            "INSERT INTO admission_scholarships \
                (id, application_id, sort_order, year, category_id, scholarship_name, \
                 provider_name, provider_type_id, duration, kip_number, amount, file_id) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)",
        )
        .bind(Uuid::new_v4())
        .bind(application_id)
        .bind(sort_order)
        .bind(row.year)
        .bind(row.category_id)
        .bind(row.scholarship_name.trim())
        .bind(row.provider_name.trim())
        .bind(row.provider_type_id)
        .bind(row.duration.as_deref())
        .bind(row.kip_number.as_deref())
        .bind(row.amount)
        .bind(row.file_id)
        .execute(&mut **tx)
        .await?;
    }
    Ok(())
}
