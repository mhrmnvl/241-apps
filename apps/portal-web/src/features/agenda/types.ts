import type { components } from '@mts241alikhlash/portal-api'

export type AgendaAdmin = components['schemas']['AgendaAdminDto']
export type AgendaSummary = components['schemas']['AgendaSummaryDto']
export type CreateAgendaInput = components['schemas']['CreateAgendaInput']
export type UpdateAgendaInput = components['schemas']['UpdateAgendaInput']
export type PublishAgendaInput = components['schemas']['PublishAgendaInput']
export type AgendaVersionInput = components['schemas']['AgendaVersionInput']
export type AgendaStatus = components['schemas']['ContentStatus']

export interface AgendaListQuery {
  page?: number
  limit?: number
  search?: string
}

export interface PublicAgendaListQuery {
  scope?: 'upcoming' | 'past'
  page?: number
  limit?: number
}

export const AGENDA_STATUS_LABELS: Record<AgendaStatus, string> = {
  DRAFT: 'Draf',
  SCHEDULED: 'Terjadwal',
  PUBLISHED: 'Terbit',
  ARCHIVED: 'Arsip',
}
