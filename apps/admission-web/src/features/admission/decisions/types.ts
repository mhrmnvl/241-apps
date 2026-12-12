import type { components } from '@mts241alikhlash/admission-api'

export type DecisionTab = components['schemas']['DecisionTab']
export type DecisionRowDto = components['schemas']['DecisionRowDto']
export type DecisionMetaDto = components['schemas']['DecisionMetaDto']
export type DecisionCountsDto = components['schemas']['DecisionCountsDto']
export type DecisionOutcomeDto = components['schemas']['DecisionOutcomeDto']
export type AcceptDecisionRequest =
  components['schemas']['AcceptDecisionRequest']
export type RejectDecisionRequest =
  components['schemas']['RejectDecisionRequest']
export type CancelDecisionRequest =
  components['schemas']['CancelDecisionRequest']
export type AcceptManyRequest = components['schemas']['AcceptManyRequest']
export type AcceptManyResponseDto =
  components['schemas']['AcceptManyResponseDto']
export type AcceptManyItemDto = components['schemas']['AcceptManyItemDto']

export type DecisionActionKind =
  'accept' | 'reject' | 'accept-many' | 'cancel-acceptance' | 'cancel-rejection'

export interface DecisionQueueQuery {
  tab?: DecisionTab
  search?: string
  waveId?: string
  page?: number
  limit?: number
}

export interface AcceptManySummary {
  accepted: number
  skipped: { name: string; reason: string }[]
}
