use platform_core::error::AppError;
use platform_core::patch::PatchField;
use sqlx::{Postgres, Transaction};

use super::models::UpdateApplicationDbInput;
use platform_core::gender::UserGender;

fn patch_str(field: &PatchField<String>) -> (bool, Option<&str>) {
    (field.is_changed(), field.value().map(String::as_str))
}

fn patch_val<T: Copy>(field: &PatchField<T>) -> (bool, Option<T>) {
    (field.is_changed(), field.value().copied())
}

fn patch_gender(field: &PatchField<UserGender>) -> (bool, Option<&'static str>) {
    (
        field.is_changed(),
        field.value().copied().map(UserGender::as_str),
    )
}

pub(crate) async fn update_identity_tx(
    tx: &mut Transaction<'_, Postgres>,
    input: &UpdateApplicationDbInput,
) -> Result<(), AppError> {
    let s = &input.scalar;
    let nickname = patch_str(&s.nickname);
    let gender = patch_gender(&s.gender);
    let bplace = patch_str(&s.birth_place);
    let bdate = patch_val(&input.birth_date);
    let nik = patch_str(&s.nik);
    let nisn = patch_str(&s.nisn);
    let rel = patch_val(&s.religion_id);
    let phone = patch_str(&s.phone);
    sqlx::query(
        "UPDATE admission_applications SET \
            full_name = COALESCE($2, full_name), \
            nickname = CASE WHEN $3 THEN $4 ELSE nickname END, \
            gender = CASE WHEN $5 THEN $6 ELSE gender END, \
            birth_place = CASE WHEN $7 THEN $8 ELSE birth_place END, \
            birth_date = CASE WHEN $9 THEN $10 ELSE birth_date END, \
            nik = CASE WHEN $11 THEN $12 ELSE nik END, \
            nisn = CASE WHEN $13 THEN $14 ELSE nisn END, \
            religion_id = CASE WHEN $15 THEN $16 ELSE religion_id END, \
            phone = CASE WHEN $17 THEN $18 ELSE phone END \
         WHERE id = $1",
    )
    .bind(input.application_id)
    .bind(s.full_name.as_deref())
    .bind(nickname.0)
    .bind(nickname.1)
    .bind(gender.0)
    .bind(gender.1)
    .bind(bplace.0)
    .bind(bplace.1)
    .bind(bdate.0)
    .bind((bdate.1).map(jiff_sqlx::Date::from))
    .bind(nik.0)
    .bind(nik.1)
    .bind(nisn.0)
    .bind(nisn.1)
    .bind(rel.0)
    .bind(rel.1)
    .bind(phone.0)
    .bind(phone.1)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub(crate) async fn update_family_address_tx(
    tx: &mut Transaction<'_, Postgres>,
    input: &UpdateApplicationDbInput,
) -> Result<(), AppError> {
    let s = &input.scalar;
    let child = patch_val(&s.child_order);
    let sib = patch_val(&s.sibling_count);
    let street = patch_str(&s.street);
    let rt = patch_str(&s.rt);
    let rw = patch_str(&s.rw);
    let postal = patch_str(&s.postal_code);
    sqlx::query(
        "UPDATE admission_applications SET \
            child_order = CASE WHEN $2 THEN $3 ELSE child_order END, \
            sibling_count = CASE WHEN $4 THEN $5 ELSE sibling_count END, \
            street = CASE WHEN $6 THEN $7 ELSE street END, \
            rt = CASE WHEN $8 THEN $9 ELSE rt END, \
            rw = CASE WHEN $10 THEN $11 ELSE rw END, \
            postal_code = CASE WHEN $12 THEN $13 ELSE postal_code END, \
            updated_at = now() \
         WHERE id = $1",
    )
    .bind(input.application_id)
    .bind(child.0)
    .bind(child.1)
    .bind(sib.0)
    .bind(sib.1)
    .bind(street.0)
    .bind(street.1)
    .bind(rt.0)
    .bind(rt.1)
    .bind(rw.0)
    .bind(rw.1)
    .bind(postal.0)
    .bind(postal.1)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub(crate) async fn update_background_refs_tx(
    tx: &mut Transaction<'_, Postgres>,
    input: &UpdateApplicationDbInput,
) -> Result<(), AppError> {
    let s = &input.scalar;
    let hobby = patch_str(&s.hobby);
    let asp = patch_str(&s.aspiration);
    let fin = patch_val(&s.financing_source_id);
    let dis = patch_val(&s.disability_type_id);
    let spec = patch_val(&s.special_need_id);
    let res = patch_val(&s.student_residence_id);
    let dist = patch_val(&s.travel_distance_id);
    let time = patch_val(&s.travel_time_id);
    let trans = patch_val(&s.transportation_id);
    sqlx::query(
        "UPDATE admission_applications SET \
            hobby = CASE WHEN $2 THEN $3 ELSE hobby END, \
            aspiration = CASE WHEN $4 THEN $5 ELSE aspiration END, \
            financing_source_id = CASE WHEN $6 THEN $7 ELSE financing_source_id END, \
            disability_type_id = CASE WHEN $8 THEN $9 ELSE disability_type_id END, \
            special_need_id = CASE WHEN $10 THEN $11 ELSE special_need_id END, \
            student_residence_id = CASE WHEN $12 THEN $13 ELSE student_residence_id END, \
            travel_distance_id = CASE WHEN $14 THEN $15 ELSE travel_distance_id END, \
            travel_time_id = CASE WHEN $16 THEN $17 ELSE travel_time_id END, \
            transportation_id = CASE WHEN $18 THEN $19 ELSE transportation_id END \
         WHERE id = $1",
    )
    .bind(input.application_id)
    .bind(hobby.0)
    .bind(hobby.1)
    .bind(asp.0)
    .bind(asp.1)
    .bind(fin.0)
    .bind(fin.1)
    .bind(dis.0)
    .bind(dis.1)
    .bind(spec.0)
    .bind(spec.1)
    .bind(res.0)
    .bind(res.1)
    .bind(dist.0)
    .bind(dist.1)
    .bind(time.0)
    .bind(time.1)
    .bind(trans.0)
    .bind(trans.1)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub(crate) async fn update_previous_school_tx(
    tx: &mut Transaction<'_, Postgres>,
    input: &UpdateApplicationDbInput,
) -> Result<(), AppError> {
    let s = &input.scalar;
    let name = patch_str(&s.previous_school_name);
    let npsn = patch_str(&s.previous_school_npsn);
    let addr = patch_str(&s.previous_school_address);
    let year = patch_val(&s.graduation_year);
    sqlx::query(
        "UPDATE admission_applications SET \
            previous_school_name = CASE WHEN $2 THEN $3 ELSE previous_school_name END, \
            previous_school_npsn = CASE WHEN $4 THEN $5 ELSE previous_school_npsn END, \
            previous_school_address = CASE WHEN $6 THEN $7 ELSE previous_school_address END, \
            graduation_year = CASE WHEN $8 THEN $9 ELSE graduation_year END \
         WHERE id = $1",
    )
    .bind(input.application_id)
    .bind(name.0)
    .bind(name.1)
    .bind(npsn.0)
    .bind(npsn.1)
    .bind(addr.0)
    .bind(addr.1)
    .bind(year.0)
    .bind(year.1)
    .execute(&mut **tx)
    .await?;
    Ok(())
}
