import type { Refusal } from '@mts241alikhlash/web-shared/utils/error-sentences'

export type ImportRowStatus = 'SUCCESS' | 'FAILED' | 'CONFLICT'

export interface ImportPreviewRow<
  TData extends object = Record<string, unknown>,
> {
  row: number
  status: ImportRowStatus
  username?: string | null
  issues?: Refusal[]
  existingId?: string | null
  data?: TData | null
}

export interface ImportColumnDescriptor {
  key: string
  header: string
  align: 'left' | 'center'
  valueMap?: Record<string, string>
}

export interface ImportResolveDecision<
  TData extends object = Record<string, unknown>,
> {
  existingId?: string
  action: 'update' | 'skip'
  data: TData
}
