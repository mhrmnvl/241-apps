import type { components } from '@mts241alikhlash/portal-api'

export type GalleryAlbumListItem =
  components['schemas']['GalleryAlbumListItemDto']
export type GalleryAlbum = components['schemas']['GalleryAlbumDto']
export type GalleryAlbumDetail = components['schemas']['GalleryAlbumDetailDto']
export type GalleryPhotoAdmin = components['schemas']['GalleryPhotoAdminDto']
export type AlbumSummary = components['schemas']['AlbumSummaryDto']
export type PublicAlbumDetail =
  components['schemas']['PublicGalleryAlbumDetailDto']
export type PublicGalleryPhoto = components['schemas']['GalleryPhotoDto']
export type CreateAlbumInput = components['schemas']['CreateAlbumInput']
export type UpdateAlbumInput = components['schemas']['UpdateAlbumInput']
export type AddAlbumPhotoInput = components['schemas']['AddAlbumPhotoInput']
export type UpdateAlbumPhotoInput =
  components['schemas']['UpdateAlbumPhotoInput']
export type PublishAlbumInput = components['schemas']['PublishAlbumInput']
export type AlbumVersionInput = components['schemas']['AlbumVersionInput']
export type AlbumStatus = components['schemas']['ContentStatus']

export interface AlbumListQuery {
  page?: number
  limit?: number
  search?: string
}

export interface PublicAlbumListQuery {
  page?: number
  limit?: number
}

export const ALBUM_STATUS_LABELS: Record<AlbumStatus, string> = {
  DRAFT: 'Draf',
  SCHEDULED: 'Terjadwal',
  PUBLISHED: 'Terbit',
  ARCHIVED: 'Arsip',
}
