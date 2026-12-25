mod admin;
mod public;

use axum::Router;
use axum::routing::{get, post, put};
use utoipa::OpenApi;

use super::domain::{
    AdminSchoolProfileDto, PublicSchoolProfileDto, SchoolProfileAboutDto,
    SchoolProfileAccreditationDto, SchoolProfileEditorialDto, SchoolProfileHeroDto,
    SchoolProfileHeroSlideDto, SchoolProfileHighlightDto,
};
use crate::modules::files::{PortalFileResponseDto, UploadFileForm};
use crate::platform::school_snapshot::{
    SchoolAcademicExtracurricularSnapshot, SchoolAcademicGradeSnapshot, SchoolAcademicSnapshot,
    SchoolAcademicSubjectGroupSnapshot, SchoolAcademicSubjectSnapshot, SchoolAcademicYearSnapshot,
    SchoolAddressPartsSnapshot, SchoolEmployeeSnapshot, SchoolIdentitySnapshot,
    SchoolLeadershipMemberDto, SchoolLiveSnapshotDto, SchoolSocialMediaSnapshot,
    SchoolStudentSnapshot,
};
use crate::shared::visibility::MediaVariant;
use crate::state::PortalState;

#[derive(OpenApi)]
#[openapi(
    paths(
        admin::handle_get_admin_profile,
        admin::handle_save_draft,
        admin::handle_publish_profile,
        admin::handle_discard_draft,
        admin::handle_upload_profile_image,
        admin::handle_stream_profile_media,
        public::handle_get_public_profile,
    ),
    components(schemas(
        AdminSchoolProfileDto,
        PublicSchoolProfileDto,
        SchoolProfileEditorialDto,
        SchoolProfileHeroDto,
        SchoolProfileHeroSlideDto,
        SchoolProfileAboutDto,
        SchoolProfileAccreditationDto,
        SchoolProfileHighlightDto,
        SchoolLiveSnapshotDto,
        SchoolIdentitySnapshot,
        SchoolAddressPartsSnapshot,
        SchoolSocialMediaSnapshot,
        SchoolAcademicSnapshot,
        SchoolAcademicYearSnapshot,
        SchoolAcademicGradeSnapshot,
        SchoolAcademicSubjectGroupSnapshot,
        SchoolAcademicSubjectSnapshot,
        SchoolAcademicExtracurricularSnapshot,
        SchoolEmployeeSnapshot,
        SchoolLeadershipMemberDto,
        SchoolStudentSnapshot,
        PortalFileResponseDto,
        UploadFileForm,
        MediaVariant,
    ))
)]
pub(crate) struct SchoolProfileApi;

pub(crate) fn router() -> Router<PortalState> {
    Router::new()
        .route(
            "/portal/school-profile",
            get(admin::handle_get_admin_profile),
        )
        .route(
            "/portal/school-profile/draft",
            put(admin::handle_save_draft),
        )
        .route(
            "/portal/school-profile/publish",
            post(admin::handle_publish_profile),
        )
        .route(
            "/portal/school-profile/discard",
            post(admin::handle_discard_draft),
        )
        .route(
            "/portal/school-profile/media/{fileId}",
            get(admin::handle_stream_profile_media),
        )
        .route(
            "/portal/public/school-profile",
            get(public::handle_get_public_profile),
        )
}

pub(crate) fn upload_router() -> Router<PortalState> {
    Router::new().route(
        "/portal/school-profile/images",
        post(admin::handle_upload_profile_image),
    )
}
