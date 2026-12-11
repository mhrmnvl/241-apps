use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::models::UpdateApplicationDbInput;
use super::writer_children::{
    propagate_shared_address_tx, replace_achievements_tx, replace_parents_tx,
    replace_scholarships_tx,
};
use super::writer_scalar::{
    update_background_refs_tx, update_family_address_tx, update_identity_tx,
    update_previous_school_tx,
};
use crate::modules::applicant::domain::region::ResolvedRegion;
use crate::modules::notifications;
use crate::shared::enums::{
    AdmissionNotificationType, AdmissionStatus, assert_transition, is_editable,
};

async fn lock_application_status(
    tx: &mut Transaction<'_, Postgres>,
    application_id: Uuid,
) -> Result<AdmissionStatus, AppError> {
    let raw: Option<String> = sqlx::query_scalar(
        "SELECT status FROM admission_applications WHERE id = $1 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(application_id)
    .fetch_optional(&mut **tx)
    .await?;
    let status_str =
        raw.ok_or_else(|| AppError::not_found("Formulir pendaftaran tidak ditemukan"))?;
    status_str
        .parse::<AdmissionStatus>()
        .map_err(|e| AppError::internal(e.to_string()))
}

async fn update_region_tx(
    tx: &mut Transaction<'_, Postgres>,
    application_id: Uuid,
    region: &ResolvedRegion,
) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE admission_applications SET \
            province_code = $2, regency_code = $3, district_code = $4, village_code = $5, \
            province = $6, city = $7, district = $8, village = $9 \
         WHERE id = $1",
    )
    .bind(application_id)
    .bind(region.province_code.as_deref())
    .bind(region.regency_code.as_deref())
    .bind(region.district_code.as_deref())
    .bind(region.village_code.as_deref())
    .bind(region.province.as_deref())
    .bind(region.city.as_deref())
    .bind(region.district.as_deref())
    .bind(region.village.as_deref())
    .execute(&mut **tx)
    .await?;
    Ok(())
}

async fn apply_children_tx(
    tx: &mut Transaction<'_, Postgres>,
    input: &UpdateApplicationDbInput,
) -> Result<(), AppError> {
    if let Some(parents) = &input.parents {
        replace_parents_tx(tx, input.application_id, parents).await?;
    }
    if input.sync_shared_address {
        propagate_shared_address_tx(tx, input.application_id).await?;
    }
    if let Some(achievements) = &input.achievements {
        replace_achievements_tx(tx, input.application_id, achievements).await?;
    }
    if let Some(scholarships) = &input.scholarships {
        replace_scholarships_tx(tx, input.application_id, scholarships).await?;
    }
    Ok(())
}

pub async fn update_application_tx(
    pool: &PgPool,
    input: &UpdateApplicationDbInput,
) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    let status = lock_application_status(&mut tx, input.application_id).await?;
    if !is_editable(status) {
        return Err(AppError::conflict(
            "APPLICATION_NOT_EDITABLE",
            "Formulir hanya bisa diubah saat masih draf atau diminta revisi",
        ));
    }
    update_identity_tx(&mut tx, input).await?;
    update_family_address_tx(&mut tx, input).await?;
    update_background_refs_tx(&mut tx, input).await?;
    update_previous_school_tx(&mut tx, input).await?;
    if let Some(region) = &input.student_region {
        update_region_tx(&mut tx, input.application_id, region).await?;
    }
    apply_children_tx(&mut tx, input).await?;
    tx.commit().await?;
    Ok(())
}

pub async fn submit_application_tx(pool: &PgPool, application_id: Uuid) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    let status = lock_application_status(&mut tx, application_id).await?;
    if status == AdmissionStatus::Rejected {
        return Err(AppError::conflict(
            "REJECTED_CANNOT_RESUBMIT",
            "Pendaftaran yang ditolak tidak bisa dikirim ulang",
        ));
    }
    assert_transition(status, AdmissionStatus::Submitted)?;
    sqlx::query(
        "UPDATE admission_applications SET status = 'SUBMITTED', submitted_at = NOW(), updated_at = NOW() WHERE id = $1",
    )
    .bind(application_id)
    .execute(&mut *tx)
    .await?;
    notifications::create_notification_in_tx(
        &mut tx,
        application_id,
        AdmissionNotificationType::StatusChange,
        "Formulir berhasil dikirim",
        "Formulir pendaftaran Anda telah kami terima dan akan diverifikasi oleh panitia. Anda akan menerima pemberitahuan setelah verifikasi selesai.",
    )
    .await?;
    tx.commit().await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;
    use platform_core::patch::PatchField;
    use sqlx::PgPool;
    use uuid::Uuid;

    use super::*;
    use crate::modules::applicant::domain::dto_request::{
        UpdateApplicationAchievementRequest, UpdateApplicationScholarshipRequest,
        UpdateMyApplicationRequest,
    };
    use crate::modules::applicant::domain::region::ResolvedRegion;
    use crate::modules::applicant::repo::models::ParentDbInput;
    use crate::shared::enums::ParentRelation;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    async fn seed_app(pool: &PgPool) -> Result<Uuid, sqlx::Error> {
        let wave_id = Uuid::new_v4();
        let app_id = Uuid::new_v4();
        let start = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap_or(NaiveDate::MIN);
        let end = NaiveDate::from_ymd_opt(2026, 12, 31).unwrap_or(NaiveDate::MAX);
        sqlx::query(
            "INSERT INTO admission_waves (id, name, code, academic_year_id, start_date, end_date, quota, registration_fee) \
             VALUES ($1, 'W', 'WR', $2, $3, $4, 10, 100000)",
        )
        .bind(wave_id)
        .bind(Uuid::new_v4())
        .bind(start)
        .bind(end)
        .execute(pool)
        .await?;
        sqlx::query(
            "INSERT INTO admission_applications (id, user_id, wave_id, registration_number, full_name, status) \
             VALUES ($1, $2, $3, 'WR-0001', 'Santri', 'DRAFT')",
        )
        .bind(app_id)
        .bind(Uuid::new_v4())
        .bind(wave_id)
        .execute(pool)
        .await?;
        Ok(app_id)
    }

    fn parent_row(
        relation: ParentRelation,
        name: &str,
        same_address: bool,
        street: Option<&str>,
    ) -> ParentDbInput {
        ParentDbInput {
            relation,
            name: name.to_owned(),
            nik: None,
            birth_place: None,
            birth_date: None,
            phone: None,
            occupation_id: None,
            education_id: None,
            income_range_id: None,
            life_status_id: None,
            domicile_id: None,
            residence_id: None,
            same_address_as_student: same_address,
            street: street.map(str::to_owned),
            rt: None,
            rw: None,
            postal_code: None,
            region: ResolvedRegion::default(),
            is_primary: relation == ParentRelation::Father,
        }
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn update_application_replaces_children_and_propagates_shared_address(
        pool: PgPool,
    ) -> TestResult {
        let app_id = seed_app(&pool).await?;
        update_application_tx(
            &pool,
            &UpdateApplicationDbInput {
                application_id: app_id,
                scalar: UpdateMyApplicationRequest {
                    street: PatchField::Set("Jl. Lama".to_owned()),
                    ..Default::default()
                },
                birth_date: PatchField::Unchanged,
                student_region: None,
                parents: Some(vec![
                    parent_row(ParentRelation::Father, "Ayah", true, None),
                    parent_row(ParentRelation::Mother, "Ibu", false, Some("Jl. Ibu")),
                ]),
                sync_shared_address: true,
                achievements: Some(vec![UpdateApplicationAchievementRequest {
                    year: 2025,
                    competition_name: "OSN".to_owned(),
                    competition_field_id: Uuid::new_v4(),
                    organizer: None,
                    competition_level_id: Uuid::new_v4(),
                    rank: "1".to_owned(),
                    file_id: None,
                }]),
                scholarships: Some(vec![UpdateApplicationScholarshipRequest {
                    year: 2025,
                    category_id: Uuid::new_v4(),
                    scholarship_name: "PIP".to_owned(),
                    provider_name: "Kemdikbud".to_owned(),
                    provider_type_id: Uuid::new_v4(),
                    duration: None,
                    kip_number: None,
                    amount: Some(300_000),
                    file_id: None,
                }]),
            },
        )
        .await?;

        update_application_tx(
            &pool,
            &UpdateApplicationDbInput {
                application_id: app_id,
                scalar: UpdateMyApplicationRequest {
                    street: PatchField::Set("Jl. Baru".to_owned()),
                    rt: PatchField::Set("01".to_owned()),
                    rw: PatchField::Set("02".to_owned()),
                    postal_code: PatchField::Set("40911".to_owned()),
                    ..Default::default()
                },
                birth_date: PatchField::Unchanged,
                student_region: None,
                parents: None,
                sync_shared_address: true,
                achievements: Some(Vec::new()),
                scholarships: None,
            },
        )
        .await?;

        let father_street: Option<String> = sqlx::query_scalar(
            "SELECT street FROM admission_application_parents WHERE application_id = $1 AND relation = 'FATHER'",
        )
        .bind(app_id)
        .fetch_one(&pool)
        .await?;
        let mother_street: Option<String> = sqlx::query_scalar(
            "SELECT street FROM admission_application_parents WHERE application_id = $1 AND relation = 'MOTHER'",
        )
        .bind(app_id)
        .fetch_one(&pool)
        .await?;
        let ach_count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*)::bigint FROM admission_achievements WHERE application_id = $1",
        )
        .bind(app_id)
        .fetch_one(&pool)
        .await?;
        let sch_count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*)::bigint FROM admission_scholarships WHERE application_id = $1",
        )
        .bind(app_id)
        .fetch_one(&pool)
        .await?;

        assert_eq!(father_street.as_deref(), Some("Jl. Baru"));
        assert_eq!(mother_street.as_deref(), Some("Jl. Ibu"));
        assert_eq!(ach_count, 0);
        assert_eq!(sch_count, 1);
        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn concurrent_partial_updates_keep_shared_parent_address_in_sync(
        pool: PgPool,
    ) -> TestResult {
        let app_id = seed_app(&pool).await?;
        update_application_tx(
            &pool,
            &UpdateApplicationDbInput {
                application_id: app_id,
                scalar: UpdateMyApplicationRequest {
                    street: PatchField::Set("Jl. Awal".to_owned()),
                    rt: PatchField::Set("01".to_owned()),
                    ..Default::default()
                },
                birth_date: PatchField::Unchanged,
                student_region: Some(ResolvedRegion {
                    province_code: Some("32".to_owned()),
                    province: Some("JAWA BARAT".to_owned()),
                    ..Default::default()
                }),
                parents: Some(vec![
                    parent_row(ParentRelation::Father, "Ayah", true, None),
                    parent_row(ParentRelation::Mother, "Ibu", false, Some("Jl. Ibu")),
                ]),
                sync_shared_address: true,
                achievements: None,
                scholarships: None,
            },
        )
        .await?;

        let clear_street = UpdateApplicationDbInput {
            application_id: app_id,
            scalar: UpdateMyApplicationRequest {
                street: PatchField::Clear,
                ..Default::default()
            },
            birth_date: PatchField::Unchanged,
            student_region: None,
            parents: None,
            sync_shared_address: true,
            achievements: None,
            scholarships: None,
        };
        let replace_with_rt = UpdateApplicationDbInput {
            application_id: app_id,
            scalar: UpdateMyApplicationRequest {
                rt: PatchField::Set("09".to_owned()),
                postal_code: PatchField::Set("40111".to_owned()),
                ..Default::default()
            },
            birth_date: PatchField::Unchanged,
            student_region: None,
            parents: Some(vec![
                parent_row(ParentRelation::Father, "Ayah", true, None),
                parent_row(ParentRelation::Mother, "Ibu", false, Some("Jl. Ibu")),
            ]),
            sync_shared_address: true,
            achievements: None,
            scholarships: None,
        };
        let (r1, r2) = tokio::join!(
            update_application_tx(&pool, &clear_street),
            update_application_tx(&pool, &replace_with_rt),
        );
        r1?;
        r2?;

        let app_addr: (
            Option<String>,
            Option<String>,
            Option<String>,
            Option<String>,
        ) = sqlx::query_as(
            "SELECT street, rt, postal_code, province FROM admission_applications WHERE id = $1",
        )
        .bind(app_id)
        .fetch_one(&pool)
        .await?;
        let father_addr: (
            Option<String>,
            Option<String>,
            Option<String>,
            Option<String>,
        ) = sqlx::query_as(
            "SELECT street, rt, postal_code, province FROM admission_application_parents \
                 WHERE application_id = $1 AND relation = 'FATHER'",
        )
        .bind(app_id)
        .fetch_one(&pool)
        .await?;
        let mother_addr: (Option<String>, Option<String>) = sqlx::query_as(
            "SELECT street, rt FROM admission_application_parents \
             WHERE application_id = $1 AND relation = 'MOTHER'",
        )
        .bind(app_id)
        .fetch_one(&pool)
        .await?;

        assert_eq!(
            app_addr,
            (
                None,
                Some("09".to_owned()),
                Some("40111".to_owned()),
                Some("JAWA BARAT".to_owned())
            )
        );
        assert_eq!(father_addr, app_addr);
        assert_eq!(mother_addr, (Some("Jl. Ibu".to_owned()), None));
        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn submit_application_sets_submitted_status_and_notification(pool: PgPool) -> TestResult {
        let app_id = seed_app(&pool).await?;
        submit_application_tx(&pool, app_id).await?;
        let status: String =
            sqlx::query_scalar("SELECT status FROM admission_applications WHERE id = $1")
                .bind(app_id)
                .fetch_one(&pool)
                .await?;
        let notif_count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*)::bigint FROM admission_notifications WHERE application_id = $1 AND type = 'STATUS_CHANGE'",
        )
        .bind(app_id)
        .fetch_one(&pool)
        .await?;
        assert_eq!(status, "SUBMITTED");
        assert_eq!(notif_count, 1);
        Ok(())
    }
}
