import type { components, operations } from '@mts241alikhlash/counseling-api'

export type Incident = components['schemas']['IncidentDto']
export type IncidentDetail = components['schemas']['IncidentDetailDto']
export type IncidentEvidence = components['schemas']['IncidentEvidenceDto']
export type IncidentKind = components['schemas']['IncidentKind']
export type IncidentStatus = components['schemas']['IncidentStatus']
export type IncidentSortBy = components['schemas']['IncidentSortBy']
export type EthicsSeverity = components['schemas']['EthicsSeverity']
export type CreateIncidentInput = components['schemas']['CreateIncidentInput']
export type UpdateIncidentInput = components['schemas']['UpdateIncidentInput']
export type ListIncidentsQuery =
  operations['handle_list_incidents']['parameters']['query']

export interface UploadEvidenceInput {
  file: File
  caption?: string
  sortOrder?: number
}
