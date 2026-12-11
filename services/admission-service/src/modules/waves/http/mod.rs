mod admin;
mod public;

use axum::Router;
use axum::routing::get;
use utoipa::OpenApi;

use crate::modules::document_types::DocumentTypeSummaryDto;
use crate::modules::waves::dto::{
    AcademicYearRefDto, ActiveWaveDto, ActiveWavesResponseDto, CreateWaveRequest,
    UpdateWaveRequest, WaveCountDto, WaveDto, WaveSummaryDto,
};
use crate::shared::response::PageMeta;
use crate::state::AdmissionState;

#[derive(OpenApi)]
#[openapi(
    paths(
        public::handle_get_active_waves,
        admin::handle_list_waves,
        admin::handle_get_wave,
        admin::handle_create_wave,
        admin::handle_update_wave,
        admin::handle_delete_wave
    ),
    components(schemas(
        AcademicYearRefDto,
        WaveCountDto,
        WaveDto,
        WaveSummaryDto,
        ActiveWaveDto,
        ActiveWavesResponseDto,
        DocumentTypeSummaryDto,
        CreateWaveRequest,
        UpdateWaveRequest,
        PageMeta
    ))
)]
pub(crate) struct WavesApi;

pub(super) fn router() -> Router<AdmissionState> {
    Router::new()
        .route(
            "/admissions/waves/active",
            get(public::handle_get_active_waves),
        )
        .route(
            "/admissions/waves",
            get(admin::handle_list_waves).post(admin::handle_create_wave),
        )
        .route(
            "/admissions/waves/{id}",
            get(admin::handle_get_wave)
                .patch(admin::handle_update_wave)
                .delete(admin::handle_delete_wave),
        )
}
