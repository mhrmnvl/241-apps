use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::enrollments;
use crate::modules::students::domain::create_inputs::ValidatedCreateWithRelations;
use crate::modules::students::domain::{CreateStudentWithRelationsInput, StudentDto};
use crate::modules::students::repo::{StudentRow, StudentWithEnrollments, commands, queries};
use crate::modules::students::use_cases::enrich::decorate_one;
use crate::modules::students::use_cases::{compensate_provisioned_account, ensure_unique_nis_nisn};
use crate::platform::account_provisioning::{ProvisionAccountInput, ProvisionAccountProfileInput};
use crate::state::StudentState;

pub(crate) async fn execute(
    state: &StudentState,
    input: CreateStudentWithRelationsInput,
) -> Result<StudentDto, AppError> {
    let data = input.validate()?;
    ensure_unique_nis_nisn(
        &state.pool,
        Some(&data.student.nis),
        Some(&data.student.nisn),
        None,
    )
    .await?;

    let password_hash = state
        .password_hasher
        .hash(data.student.password.clone())
        .await?;
    let provision_input = build_provision_input(&data, password_hash);
    let provisioned = state
        .account_provisioning
        .provision(&provision_input)
        .await?;

    let student = match commands::create_with_relations_tx(
        &state.pool,
        provisioned.id,
        &data.student.nis,
        &data.student.nisn,
        data.student.grade_id,
        &data.parents,
    )
    .await
    {
        Ok(row) => row,
        Err(err) => {
            compensate_provisioned_account(state, provisioned.id).await;
            return Err(err);
        }
    };

    let row = attach_optional_enrollment(state, student, data.student.classroom_id).await?;
    decorate_one(state, row).await
}

async fn attach_optional_enrollment(
    state: &StudentState,
    student: StudentRow,
    classroom_id: Option<Uuid>,
) -> Result<StudentWithEnrollments, AppError> {
    if let Some(cid) = classroom_id {
        enrollments::ensure_enrollment(state, student.id, cid).await?;
        let mut attached = queries::attach_enrollments(&state.pool, vec![student]).await?;
        return attached
            .pop()
            .ok_or_else(|| AppError::internal("missing created student row"));
    }
    Ok(StudentWithEnrollments {
        student,
        enrollment_classroom_ids: Vec::new(),
    })
}

fn build_provision_input(
    data: &ValidatedCreateWithRelations,
    password_hash: String,
) -> ProvisionAccountInput {
    ProvisionAccountInput {
        identifier: data.student.identifier.clone(),
        password_hash,
        role_code: Some("STUDENT".to_owned()),
        profile: Some(ProvisionAccountProfileInput {
            name: data.student.name.clone(),
            nik: data.student.nik.clone(),
            gender: data.student.gender.as_str().to_owned(),
            birth_place: data.student.birth_place.clone(),
            birth_date: data.student.birth_date,
            email: data.student.email.clone(),
            phone: data.student.phone.clone(),
            address: data.address.clone(),
        }),
    }
}
