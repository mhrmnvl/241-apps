import type { RowData } from '@tanstack/vue-table'
import type { DataTableColumnDef } from '../dataTableFeatures'
import { FIXED_COLUMNS, metaOf } from './columnSorting'
import type { TableColumnOf } from './types'

export const CHOOSABLE_FROM = 10

export function columnLabel<TData extends RowData>(
  column: TableColumnOf<TData>,
): string | undefined {
  const { header } = column.columnDef
  return (
    metaOf(column.columnDef).mobileLabel ??
    (typeof header === 'string' ? header : undefined)
  )
}

export function mainColumn<TData extends RowData>(
  columns: TableColumnOf<TData>[],
): TableColumnOf<TData> | undefined {
  const shown = columns.filter(
    ({ id, columnDef }) =>
      !FIXED_COLUMNS.includes(id) && metaOf(columnDef).mobile !== 'hide',
  )
  return (
    shown.find(({ columnDef }) => metaOf(columnDef).mobile === 'title') ??
    shown.find(({ columnDef }) => metaOf(columnDef).strong) ??
    shown.at(0)
  )
}

export function choosableColumns<TData extends RowData>(
  columns: TableColumnOf<TData>[],
): TableColumnOf<TData>[] {
  const main = mainColumn(columns)
  return columns.filter(
    (column) =>
      column !== main &&
      !FIXED_COLUMNS.includes(column.id) &&
      column.getCanHide() &&
      columnLabel(column),
  )
}

export function choiceKey<TData extends RowData>(
  columns: DataTableColumnDef<TData>[],
): string {
  const ids = columns.map((column) => {
    const { id, accessorKey } = column as { id?: string; accessorKey?: string }
    return id ?? accessorKey
  })
  return `table-columns:${ids.join('|')}`
}
