mod domain;
pub mod dto;
mod http;
mod repo;
mod use_cases;

use axum::Router;

use crate::state::AdmissionState;

pub use domain::{
    MOVABLE_STATUSES, TargetWaveCandidate, WaveCapacity, WaveRow, is_wave_full, pick_target_wave,
};
pub(crate) use http::WavesApi;
pub use repo::{
    count_filled_by_wave, find_active_wave, find_open_wave, is_wave_full_by_id, is_wave_unexpired,
};

pub(crate) fn router() -> Router<AdmissionState> {
    http::router()
}
