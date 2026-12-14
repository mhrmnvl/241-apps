import type { DataTableColumnDef } from '@mts241alikhlash/ui'
import type { PaginationMeta } from '@mts241alikhlash/web-shared/types/api'

export * from './accounting'
export * from './billing'
export * from './reports'

export type TableColumn<TData extends object> = DataTableColumnDef<TData>

export interface DateRangeValue {
  start: string
  end: string
}

export interface PaginatedResult<T> {
  data: T[]
  meta: PaginationMeta
}
