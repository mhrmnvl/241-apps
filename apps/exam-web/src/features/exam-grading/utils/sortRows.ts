import type { DataTableColumnDef } from '@mts241alikhlash/ui'

export type GradingProgress = 'DONE' | 'PARTIAL' | 'NONE'

export function gradingProgress(
  sessions: number,
  awaiting: number,
): GradingProgress | null {
  if (sessions === 0) return null
  if (awaiting === 0) return 'DONE'
  return awaiting >= sessions ? 'NONE' : 'PARTIAL'
}

export const progressRank = (progress: GradingProgress | null): number =>
  progress === null ? 0 : { NONE: 1, PARTIAL: 2, DONE: 3 }[progress]

type SortKey = string | number

export function withSortValues<T extends object>(
  columns: DataTableColumnDef<T>[],
  keys: Record<string, (row: T) => SortKey>,
): DataTableColumnDef<T>[] {
  return columns.map((column) => {
    const key = keys[String(column.id)]
    return key === undefined
      ? column
      : { ...column, meta: { ...column.meta, sortValue: key } }
  })
}
