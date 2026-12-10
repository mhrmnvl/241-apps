mod inputs;
mod lifecycle_rules;
mod models;
mod validation;

pub(crate) use inputs::{
    AddAlbumPhotoInput, AdminAlbumListQuery, AlbumVersionInput, CreateAlbumInput,
    PublicAlbumDetailQuery, PublicAlbumListQuery, PublishAlbumInput, ReorderAlbumPhotosInput,
    UpdateAlbumInput, UpdateAlbumPhotoInput, ValidatedAlbumUpdate,
};
pub(crate) use lifecycle_rules::{
    apply_patch, escape_like_pattern, normalize_pagination, validate_reorder_ids,
    validate_schedule_time, validate_version,
};
pub use models::{
    AlbumMetaRecord, AlbumSummaryDto, GalleryAlbumDetailDto, GalleryAlbumDto,
    GalleryAlbumListItemDto, GalleryPhotoAdminDto, GalleryPhotoDto, PublicGalleryAlbumDetailDto,
    PublicGalleryPhotosDto,
};
pub(crate) use models::{AlbumRecord, PhotoRecord, to_album_dto, to_photo_admin_dto};
