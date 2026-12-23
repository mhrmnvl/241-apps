use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use uuid::Uuid;

use super::class_data::{ClassData, ensure_same_class, load_class};
use super::domain::{PersisReportSetting, file_segment};
use super::dtos::{
    PersisClassStatusDto, PersisPackageInfoDto, PersisReportSettingDto, PersisSubjectState,
    PersisSubjectStatusDto,
};
use super::package::{PackageFile, PersisPackage, read_package};
use super::repo;
use super::roster::build_roster;
use super::status::{program_categories, program_statuses, scores_of, subject_status};
use super::workbook::{SubjectContent, fill_programs, fill_subject, write_zip};
use crate::state::AssessmentState;

pub(super) struct Download {
    pub file_name: String,
    pub bytes: Vec<u8>,
}

async fn off_thread<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, AppError> + Send + 'static,
) -> Result<T, AppError> {
    tokio::task::spawn_blocking(work)
        .await
        .map_err(|err| AppError::internal(format!("package task failed: {err}")))?
}

async fn load_setting(state: &AssessmentState) -> Result<PersisReportSetting, AppError> {
    Ok(repo::find_setting(&state.pool).await?.unwrap_or_default())
}

pub(super) async fn get_setting(
    state: &AssessmentState,
) -> Result<PersisReportSettingDto, AppError> {
    Ok(load_setting(state).await?.into())
}

pub(super) async fn replace_setting(
    state: &AssessmentState,
    dto: PersisReportSettingDto,
) -> Result<PersisReportSettingDto, AppError> {
    let setting = PersisReportSetting::try_from(dto)?;
    repo::save_setting(&state.pool, &setting).await?;
    Ok(setting.into())
}

fn class_status(
    package: &PersisPackage,
    info: PersisPackageInfoDto,
    class: &ClassData,
    setting: &PersisReportSetting,
) -> PersisClassStatusDto {
    PersisClassStatusDto {
        package: Some(info),
        subjects: package
            .subjects
            .iter()
            .map(|subject| subject_status(&subject.name, class, setting))
            .collect(),
        programs: program_statuses(package, &program_categories(package, class, setting)),
    }
}

pub(super) async fn upload_package(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    classroom_id: Uuid,
    bytes: Vec<u8>,
) -> Result<PersisClassStatusDto, AppError> {
    let user_id = user.user_uuid()?;
    let (package, archive) = off_thread(move || Ok((read_package(&bytes)?, bytes))).await?;
    let class = load_class(state, classroom_id).await?;
    ensure_same_class(&package, &class)?;
    let setting = load_setting(state).await?;
    let uploaded_at = repo::save_package(
        &state.pool,
        classroom_id,
        class.semester_id,
        &package.code,
        &archive,
        user_id,
    )
    .await?;
    let info = PersisPackageInfoDto {
        package_code: package.code.clone(),
        uploaded_at,
    };
    Ok(class_status(&package, info, &class, &setting))
}

pub(super) async fn get_status(
    state: &AssessmentState,
    classroom_id: Uuid,
) -> Result<PersisClassStatusDto, AppError> {
    let class = load_class(state, classroom_id).await?;
    let Some(stored) = repo::find_package(&state.pool, classroom_id, class.semester_id).await?
    else {
        return Ok(PersisClassStatusDto {
            package: None,
            subjects: Vec::new(),
            programs: Vec::new(),
        });
    };
    let setting = load_setting(state).await?;
    let package = off_thread(move || read_package(&stored.archive)).await?;
    let info = PersisPackageInfoDto {
        package_code: stored.package_code,
        uploaded_at: stored.uploaded_at,
    };
    Ok(class_status(&package, info, &class, &setting))
}

pub(super) async fn download_roster(
    state: &AssessmentState,
    classroom_id: Uuid,
) -> Result<Download, AppError> {
    let class = load_class(state, classroom_id).await?;
    Ok(Download {
        file_name: format!("Daftar_Siswa_{}.xlsx", file_segment(&class.class_code)),
        bytes: build_roster(&class.students)?,
    })
}

pub(super) async fn download_filled(
    state: &AssessmentState,
    classroom_id: Uuid,
) -> Result<Download, AppError> {
    let class = load_class(state, classroom_id).await?;
    let stored = repo::find_package(&state.pool, classroom_id, class.semester_id)
        .await?
        .ok_or_else(|| AppError::not_found("PERSIS_PACKAGE_NOT_FOUND"))?;
    let setting = load_setting(state).await?;
    off_thread(move || fill_package(&stored.archive, &class, &setting)).await
}

fn summary_line(status: &PersisSubjectStatusDto) -> String {
    let state = match status.state {
        PersisSubjectState::Ready => "lengkap",
        PersisSubjectState::Incomplete => "belum lengkap",
        PersisSubjectState::Unmapped => "tidak dipetakan",
    };
    let left_out = if status.scored == 0 {
        ", tidak disertakan"
    } else {
        ""
    };
    format!(
        "{}: {state} ({}/{}){left_out}",
        status.persis_name, status.scored, status.total
    )
}

fn fill_package(
    archive: &[u8],
    class: &ClassData,
    setting: &PersisReportSetting,
) -> Result<Download, AppError> {
    let package = read_package(archive)?;
    ensure_same_class(&package, class)?;
    let categories = program_categories(&package, class, setting);
    let mut files = vec![PackageFile {
        bytes: fill_programs(&package.program_file.bytes, &categories)?,
        path: package.program_file.path.clone(),
    }];
    let mut summary = vec![
        format!(
            "Paket {} kelas {} semester {} {}",
            package.code, class.class_code, class.semester, class.academic_year
        ),
        String::new(),
    ];
    for subject in package.subjects {
        let status = subject_status(&subject.name, class, setting);
        summary.push(summary_line(&status));
        let Some(source) = status.source_subject.filter(|_| status.scored > 0) else {
            continue;
        };
        let content = SubjectContent {
            teacher: status.teacher.as_deref().unwrap_or_default(),
            descriptions: &setting.descriptions(&subject.name),
            scores: &scores_of(class, &source),
        };
        files.push(PackageFile {
            bytes: fill_subject(&subject.file.bytes, &content)?,
            path: subject.file.path,
        });
    }
    summary.push(String::new());
    files.push(PackageFile {
        path: "RINGKASAN.txt".to_owned(),
        bytes: summary.join("\r\n").into_bytes(),
    });
    Ok(Download {
        file_name: format!(
            "Rapor_Digital_{}_{}.zip",
            file_segment(&package.code),
            file_segment(&class.class_code)
        ),
        bytes: write_zip(&files)?,
    })
}
