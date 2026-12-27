import type { components, operations } from '@mts241alikhlash/library-api'

export type LoanFine = components['schemas']['LoanFine']
export type FineStatus = components['schemas']['FineStatus']
export type FineReason = components['schemas']['FineReason']
export type WaiveFineInput = components['schemas']['WaiveFineInput']
export type ListFinesQuery = NonNullable<
  operations['handle_list_fines']['parameters']['query']
>
export type CollectedFinesQuery =
  operations['handle_collected_fines']['parameters']['query']
