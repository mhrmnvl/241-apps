import type { components, operations } from '@mts241alikhlash/counseling-api'

export type GatePass = components['schemas']['GatePassDto']
export type GatePassDirection = components['schemas']['GatePassDirection']
export type GatePassReasonCategory =
  components['schemas']['GatePassReasonCategory']
export type GatePassStatus = components['schemas']['GatePassStatus']
export type GatePassSortBy = components['schemas']['GatePassSortBy']
export type CreateGatePassInput = components['schemas']['CreateGatePassInput']
export type UpdateGatePassInput = components['schemas']['UpdateGatePassInput']
export type ListGatePassesQuery =
  operations['handle_list_gate_passes']['parameters']['query']
