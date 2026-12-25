import { computed } from 'vue'
import type { EmitFn } from 'vue'
import type { RowData } from '@tanstack/vue-table'
import { FIXED_COLUMNS, metaOf } from './columnSorting'
import type { DataTableEmits, DataTableProps, TableColumnOf } from './types'

type SortState = 'asc' | 'desc' | false

export function useColumnSort<TData extends RowData>(
  props: DataTableProps<TData>,
  emit: EmitFn<DataTableEmits<TData>>,
) {
  const isControlled = computed(() => props.sort !== undefined)
  const holdsEveryRow = computed(
    () =>
      props.totalItems === undefined || props.totalItems === props.data.length,
  )

  function canSort(column: TableColumnOf<TData>): boolean {
    const { sortable } = metaOf(column.columnDef)
    if (sortable === false || FIXED_COLUMNS.includes(column.id)) return false
    if (isControlled.value) return sortable === true
    return holdsEveryRow.value && column.getCanSort()
  }

  function sortState(column: TableColumnOf<TData>): SortState {
    if (!isControlled.value) return column.getIsSorted()
    if (props.sort?.id !== column.id) return false
    return props.sort.desc ? 'desc' : 'asc'
  }

  function ariaSort(column: TableColumnOf<TData>) {
    if (!canSort(column)) return undefined
    const state = sortState(column)
    if (!state) return 'none'
    return state === 'asc' ? 'ascending' : 'descending'
  }

  function toggleSort(column: TableColumnOf<TData>, event: Event): void {
    if (!isControlled.value) {
      column.getToggleSortingHandler()?.(event)
      return
    }
    const state = sortState(column)
    emit(
      'update:sort',
      state === 'desc' ? null : { id: column.id, desc: state === 'asc' },
    )
  }

  return { isControlled, canSort, sortState, ariaSort, toggleSort }
}
