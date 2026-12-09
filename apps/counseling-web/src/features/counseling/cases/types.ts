import type { components, operations } from '@mts241alikhlash/counseling-api'

export type CaseItem = components['schemas']['CaseDto']
export type CaseDetail = components['schemas']['CaseDetailDto']
export type LinkedCaseIncident = components['schemas']['LinkedCaseIncidentDto']
export type CounselingSession = components['schemas']['CounselingSessionDto']
export type CaseCategory = components['schemas']['CaseCategory']
export type CaseSource = components['schemas']['CaseSource']
export type CaseStatus = components['schemas']['CaseStatus']
export type CaseSortBy = components['schemas']['CaseSortBy']
export type SessionMethod = components['schemas']['SessionMethod']
export type CreateCaseInput = components['schemas']['CreateCaseInput']
export type UpdateCaseInput = components['schemas']['UpdateCaseInput']
export type SyncCaseIncidentsInput =
  components['schemas']['SyncCaseIncidentsInput']
export type CreateSessionInput = components['schemas']['CreateSessionInput']
export type UpdateSessionInput = components['schemas']['UpdateSessionInput']
export type ListCasesQuery =
  operations['handle_list_cases']['parameters']['query']
