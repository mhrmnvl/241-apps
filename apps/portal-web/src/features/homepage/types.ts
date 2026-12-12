import type { components } from '@mts241alikhlash/portal-api'
import type { AgendaSummary } from '@/features/agenda'
import type { AlbumSummary } from '@/features/gallery'
import type { PostSummary } from '@/features/post'

export type HomepageSectionKind = components['schemas']['HomepageSectionKind']
export type HomepageItem = components['schemas']['HomepageItemDto']
export type HomepageSection = components['schemas']['HomepageSectionDto']
export type HomepageResponse = components['schemas']['HomepageResponseDto']
export type HomepageSectionSetting =
  components['schemas']['HomepageSectionSettingDto']
export type UpdateHomepageSectionInput =
  components['schemas']['UpdateHomepageSectionInput']

export const SECTION_TITLES: Record<string, string> = {
  berita: 'Berita Terbaru',
  agenda: 'Agenda Terdekat',
  pengumuman: 'Pengumuman',
  galeri: 'Galeri',
}

export const SECTION_LINKS: Record<string, string> = {
  berita: '/news',
  agenda: '/agenda',
  pengumuman: '/announcements',
  galeri: '/gallery',
}

export function isPostSummary(item: HomepageItem): item is PostSummary {
  return 'summary' in item && 'type' in item
}

export function isAgendaSummary(item: HomepageItem): item is AgendaSummary {
  return 'startTime' in item && 'location' in item
}

export function isAlbumSummary(item: HomepageItem): item is AlbumSummary {
  return 'eventDate' in item && 'photoCount' in item
}
