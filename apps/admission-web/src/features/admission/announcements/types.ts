import type { components } from '@mts241alikhlash/admission-api'

export type AnnouncementDto = components['schemas']['AnnouncementDto']
export type CreateAnnouncementRequest =
  components['schemas']['CreateAnnouncementRequest']
export type UpdateAnnouncementRequest =
  components['schemas']['UpdateAnnouncementRequest']

export interface AnnouncementListQuery {
  isPublished?: boolean
  waveId?: string
  search?: string
  page?: number
  limit?: number
}

export interface AnnouncementFormPayload {
  title: string
  content: string
  waveId: string | null
}
