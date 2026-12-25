import type { ColumnDef, RowData, SortFn } from '@tanstack/vue-table'
import { compareGrades } from '@mts241alikhlash/web-shared/utils/grade'
import type {
  DataTableColumnDef,
  DataTableFeatures,
} from '../dataTableFeatures'
import type { TableColumnMeta } from '../tableColumn'

export const FIXED_COLUMNS = ['no', 'select', 'actions']

const ACTIONS_WIDTH = 56

const MONTHS: Record<string, number> = {
  jan: 0,
  feb: 1,
  mar: 2,
  apr: 3,
  mei: 4,
  jun: 5,
  jul: 6,
  ag: 7,
  sep: 8,
  okt: 9,
  nov: 10,
  des: 11,
}

const WORDED_DATE = /(\d{1,2})\s+([A-Za-z]{3,})\.?\s+(\d{4})/
const NUMERIC_DATE = /(\d{1,2})[/-](\d{1,2})[/-](\d{4})/

const sortCollator = new Intl.Collator('id', { numeric: true })

function dateKeyOf(text: string): number | null {
  const worded = WORDED_DATE.exec(text)
  if (worded) {
    const lower = worded[2].toLowerCase()
    const month = MONTHS[lower.slice(0, 3)] ?? MONTHS[lower.slice(0, 2)]
    if (month !== undefined) {
      return Date.UTC(Number(worded[3]), month, Number(worded[1]))
    }
  }
  const numeric = NUMERIC_DATE.exec(text)
  if (numeric) {
    return Date.UTC(
      Number(numeric[3]),
      Number(numeric[2]) - 1,
      Number(numeric[1]),
    )
  }
  return null
}

function compareSortText(left: string, right: string): number {
  const leftDate = dateKeyOf(left)
  const rightDate = dateKeyOf(right)
  if (leftDate !== null && rightDate !== null && leftDate !== rightDate) {
    return leftDate - rightDate
  }
  return sortCollator.compare(left, right)
}

function sortBy<TData extends RowData>(
  compare: (left: string, right: string) => number,
): SortFn<DataTableFeatures, TData> {
  return (left, right, columnId) =>
    compare(
      String(left.getValue(columnId) ?? ''),
      String(right.getValue(columnId) ?? ''),
    )
}

export function metaOf<TData extends RowData>(
  column: Pick<ColumnDef<DataTableFeatures, TData, unknown>, 'meta'>,
): TableColumnMeta<TData> {
  return column.meta ?? {}
}

export function columnKey<TData extends RowData>(
  column: DataTableColumnDef<TData>,
): string | undefined {
  return (column as { id?: string }).id
}

export function withSorting<TData extends RowData>(
  column: DataTableColumnDef<TData>,
): DataTableColumnDef<TData> {
  const key = columnKey(column)
  if (key === 'actions') {
    return column.size === undefined
      ? { ...column, size: ACTIONS_WIDTH }
      : column
  }
  if ('columns' in column || (key !== undefined && FIXED_COLUMNS.includes(key)))
    return column

  const { sortKind, sortValue, mobileValue } = metaOf(column)
  const grade = sortKind === 'grade'
  if ('accessorKey' in column || 'accessorFn' in column) {
    return grade
      ? {
          ...column,
          sortFn: sortBy<TData>(compareGrades),
        }
      : column
  }
  const read = sortValue ?? mobileValue
  if (!read) return column
  return {
    ...column,
    accessorFn: (row: TData) => read(row) ?? '',
    sortFn: sortBy<TData>(grade ? compareGrades : compareSortText),
  }
}
