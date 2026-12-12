import type { components } from '@mts241alikhlash/portal-api'

export type PostType = components['schemas']['PostType']
export type ContentStatus = components['schemas']['ContentStatus']
export type PostCategoryRef = components['schemas']['PostCategoryRefDto']
export type PostTagRef = components['schemas']['PostTagRefDto']
export type PostAdminSummary = components['schemas']['PostAdminSummaryDto']
export type PostAdminDetail = components['schemas']['PostAdminDetailDto']
export type PostSummary = components['schemas']['PostSummaryDto']
export type PostDetail = components['schemas']['PostDetailDto']
export type CreatePostInput = components['schemas']['CreatePostInput']
export type UpdatePostInput = components['schemas']['UpdatePostInput']
export type PublishPostInput = components['schemas']['PublishPostInput']
export type PinPostInput = components['schemas']['PinPostInput']
export type VersionInput = components['schemas']['VersionInput']

export type PublicPostTypeSlug = 'berita' | 'artikel' | 'pengumuman'

export interface PostListQuery {
  page?: number
  limit?: number
  type?: PostType
  status?: ContentStatus
  categoryId?: string
  search?: string
  includeDeleted?: boolean
}

export interface PublicPostListQuery {
  type: PostType
  page?: number
  limit?: number
  categorySlug?: string
  tagSlug?: string
  search?: string
  scope?: 'active' | 'archive'
}

export const POST_TYPE_LABELS: Record<PostType, string> = {
  BERITA: 'Berita',
  ARTIKEL: 'Artikel',
  PENGUMUMAN: 'Pengumuman',
}

export const POST_TYPE_API_SLUGS: Record<PostType, PublicPostTypeSlug> = {
  BERITA: 'berita',
  ARTIKEL: 'artikel',
  PENGUMUMAN: 'pengumuman',
}

export const POST_TYPE_ROUTE_PATHS: Record<PostType, string> = {
  BERITA: '/news',
  ARTIKEL: '/articles',
  PENGUMUMAN: '/announcements',
}

export const POST_TYPE_ADMIN_ROUTES: Record<PostType, string> = {
  BERITA: '/admin/news',
  ARTIKEL: '/admin/articles',
  PENGUMUMAN: '/admin/announcements',
}

export const CONTENT_STATUS_LABELS: Record<ContentStatus, string> = {
  DRAFT: 'Draf',
  SCHEDULED: 'Terjadwal',
  PUBLISHED: 'Terbit',
  ARCHIVED: 'Arsip',
}

export const POST_MISSING_FIELD_LABELS: Record<string, string> = {
  title: 'Judul',
  summary: 'Ringkasan',
  body: 'Isi konten',
  categoryId: 'Kategori',
  coverFileId: 'Gambar sampul',
  coverAltText: 'Teks alternatif sampul',
}

export function normalizePostType(raw: unknown): PostType {
  if (raw === 'ARTIKEL' || raw === 'PENGUMUMAN' || raw === 'BERITA') return raw
  return 'BERITA'
}
