use platform_core::error::AppError;
use platform_core::patch::PatchField;
use uuid::Uuid;

use crate::modules::enrollments::ensure;
use crate::modules::students::domain::UpdateStudentInput;
use crate::modules::students::domain::bulk_import_validation::{
    build_create_input, parse_gender, validate_optional_email, validate_optional_phone,
};
use crate::modules::students::domain::validation::{
    MAX_BIRTH_PLACE_LEN, MAX_NAME_LEN, MAX_NIK_LEN, MAX_NIS_LEN, validate_required_text,
};
use crate::modules::students::http::import_export_dto::{
    BulkImportResolveAction, BulkImportStudentRowDto, ResolveBulkImportConflictDto,
    ResolveBulkImportConflictsDto, ResolveBulkImportErrorDto, ResolveBulkImportResponseDto,
};
use crate::modules::students::repo::queries;
use crate::modules::students::use_cases::academic_refs::{
    ResolvedAcademicRefs, resolve_academic_refs,
};
use crate::modules::students::use_cases::{create, ensure_unique_nis_nisn, update};
use crate::platform::account_provisioning::UpdateAccountProfileInput;
use crate::shared::date::require_date;
use crate::state::StudentState;

const MAX_RESOLVE_CONFLICTS: usize = 1000;

pub(crate) async fn execute(
    state: &StudentState,
    input: ResolveBulkImportConflictsDto,
) -> Result<ResolveBulkImportResponseDto, AppError> {
    if input.conflicts.len() > MAX_RESOLVE_CONFLICTS {
        return Err(AppError::bad_request(format!(
            "Jumlah item konflik maksimal {MAX_RESOLVE_CONFLICTS}"
        )));
    }
    let refs = resolve_academic_refs(
        state,
        input
            .conflicts
            .iter()
            .filter(|item| item.action == BulkImportResolveAction::Update)
            .map(|item| &item.data),
    )
    .await?;

    let total = input.conflicts.len();
    let mut updated = 0usize;
    let mut skipped = 0usize;
    let mut failed = 0usize;
    let mut errors = Vec::new();

    for (index, item) in input.conflicts.into_iter().enumerate() {
        if item.action == BulkImportResolveAction::Skip {
            skipped += 1;
            continue;
        }
        match apply_item(state, &item, &refs).await {
            Ok(()) => updated += 1,
            Err(err) if is_capturable_row_error(&err) => {
                failed += 1;
                errors.push(record_row_error(index, item.existing_id, &err));
            }
            Err(err) => return Err(err),
        }
    }

    Ok(ResolveBulkImportResponseDto {
        total,
        updated,
        skipped,
        failed,
        errors,
    })
}

fn is_capturable_row_error(err: &AppError) -> bool {
    matches!(
        err,
        AppError::BadRequest { .. } | AppError::NotFound { .. } | AppError::Conflict { .. }
    )
}

fn record_row_error(
    index: usize,
    existing_id: Option<Uuid>,
    err: &AppError,
) -> ResolveBulkImportErrorDto {
    let existing_id = existing_id.map_or_else(|| "NEW_ROW".to_owned(), |id| id.to_string());
    tracing::warn!(
        index,
        existing_id = %existing_id,
        error = %err,
        "failed to resolve bulk import student item"
    );
    ResolveBulkImportErrorDto {
        index,
        existing_id,
        error: err.to_string(),
    }
}

async fn apply_item(
    state: &StudentState,
    item: &ResolveBulkImportConflictDto,
    refs: &ResolvedAcademicRefs,
) -> Result<(), AppError> {
    let grade_id = item
        .data
        .grade
        .and_then(|level| refs.grades.get(&level).copied());
    let classroom_id = item
        .data
        .classroom_code
        .as_deref()
        .map(str::trim)
        .filter(|code| !code.is_empty())
        .map(|code| {
            refs.classrooms
                .get(code)
                .copied()
                .ok_or_else(|| AppError::not_found(format!("Kelas {code} tidak ditemukan")))
        })
        .transpose()?;

    if let Some(existing_id) = resolve_target_id(state, item).await? {
        update_existing_student(state, existing_id, &item.data, grade_id, classroom_id).await
    } else {
        let input = build_create_input(&item.data, grade_id, classroom_id)?;
        create::execute(state, input).await?;
        Ok(())
    }
}

async fn resolve_target_id(
    state: &StudentState,
    item: &ResolveBulkImportConflictDto,
) -> Result<Option<Uuid>, AppError> {
    if let Some(id) = item.existing_id {
        return Ok(Some(id));
    }
    let nis = item.data.nis.trim();
    if let Some(id) = queries::find_id_by_nis(&state.pool, nis).await? {
        return Ok(Some(id));
    }
    queries::find_id_by_nisn(&state.pool, item.data.nisn.trim()).await
}

async fn update_existing_student(
    state: &StudentState,
    existing_id: Uuid,
    data: &BulkImportStudentRowDto,
    grade_id: Option<Uuid>,
    classroom_id: Option<Uuid>,
) -> Result<(), AppError> {
    let (nis, nisn, profile) = build_profile_update(data)?;
    let user_id = queries::find_user_id_by_student_id(&state.pool, existing_id)
        .await?
        .ok_or_else(|| AppError::not_found("Data siswa tidak ditemukan"))?;
    ensure_unique_nis_nisn(&state.pool, Some(&nis), Some(&nisn), Some(existing_id)).await?;
    let class = ensure::resolve(state, classroom_id).await?;
    if let Some(class) = &class {
        ensure::precheck(&state.pool, class, Some(existing_id)).await?;
    }
    state
        .account_provisioning
        .update_profile(user_id, &profile)
        .await?;

    let update_input = UpdateStudentInput {
        nis: Some(nis),
        nisn: Some(nisn),
        grade_id: grade_id.map_or(PatchField::Unchanged, PatchField::Set),
        ..Default::default()
    };
    update::update_raw(state, existing_id, update_input, class.as_ref()).await?;
    Ok(())
}

fn build_profile_update(
    data: &BulkImportStudentRowDto,
) -> Result<(String, String, UpdateAccountProfileInput), AppError> {
    let nis = validate_required_text(&data.nis, MAX_NIS_LEN, "NIS")?;
    let nisn = validate_required_text(&data.nisn, MAX_NIS_LEN, "NISN")?;
    let gender = parse_gender(data.gender.as_deref())?;
    let profile = UpdateAccountProfileInput {
        name: Some(validate_required_text(&data.name, MAX_NAME_LEN, "Nama")?),
        nik: Some(validate_required_text(&data.nik, MAX_NIK_LEN, "NIK")?),
        gender: Some(gender.as_str().to_owned()),
        birth_place: Some(validate_required_text(
            &data.birth_place,
            MAX_BIRTH_PLACE_LEN,
            "Tempat lahir",
        )?),
        birth_date: Some(require_date(&data.birth_date)?),
        email: validate_optional_email(data.email.clone())?,
        phone: validate_optional_phone(data.phone.clone())?,
    };
    Ok((nis, nisn, profile))
}
