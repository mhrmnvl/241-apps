import type { components } from '@mts241alikhlash/portal-api'

export type PortalPage = components['schemas']['PortalPageDto']
export type PublicPage = components['schemas']['PublicPageDto']
export type CreatePageInput = components['schemas']['CreatePageInput']
export type UpdatePageInput = components['schemas']['UpdatePageInput']
export type PageVersionInput = components['schemas']['PageVersionInput']
export type PageStatus = components['schemas']['ContentStatus']

export type NavItem = components['schemas']['NavItemDto']
export type PublicNavItem = components['schemas']['PublicNavItemDto']
export type CreateNavItemInput = components['schemas']['CreateNavItemInput']
export type UpdateNavItemInput = components['schemas']['UpdateNavItemInput']

export const PAGE_STATUS_LABELS: Record<PageStatus, string> = {
  DRAFT: 'Draf',
  SCHEDULED: 'Terjadwal',
  PUBLISHED: 'Terbit',
  ARCHIVED: 'Arsip',
}

export const NAV_ROUTE_KEYS = [
  { value: 'berita', label: 'Berita' },
  { value: 'artikel', label: 'Artikel' },
  { value: 'pengumuman', label: 'Pengumuman' },
  { value: 'agenda', label: 'Agenda' },
  { value: 'galeri', label: 'Galeri' },
] as const
