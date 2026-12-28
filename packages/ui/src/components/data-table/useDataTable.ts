import { computed, ref, watch } from 'vue'
import type { EmitFn } from 'vue'
import { useTable } from '@tanstack/vue-table'
import type {
  ColumnFiltersState,
  ColumnPinningState,
  RowData,
  RowSelectionState,
  SortingState,
  Updater,
} from '@tanstack/vue-table'
import { PAGINATION } from '@mts241alikhlash/web-shared/constants/pagination'
import { dataTableFeatures } from '../dataTableFeatures'
import { columnKey, withSorting } from './columnSorting'
import type { DataTableEmits, DataTableProps } from './types'
import { useColumnChoice } from './useColumnChoice'

function resolve<T>(updater: Updater<T>, current: T): T {
  return typeof updater === 'function'
    ? (updater as (old: T) => T)(current)
    : updater
}

export function useDataTable<TData extends RowData>(
  props: DataTableProps<TData>,
  emit: EmitFn<DataTableEmits<TData>>,
  hasFooter: () => boolean,
) {
  const sorting = ref<SortingState>([])
  const columnFilters = ref<ColumnFiltersState>([])
  const rowSelection = ref<RowSelectionState>({})
  const pagination = ref({
    pageIndex: 0,
    pageSize: props.pageSize ?? PAGINATION.DEFAULT_PAGE_SIZE,
  })
  const columnPinning = computed<ColumnPinningState>(() =>
    props.pinnedColumns
      ? {
          start: props.pinnedColumns.left ?? [],
          end: props.pinnedColumns.right ?? [],
        }
      : { start: [], end: ['actions'] },
  )
  const columns = computed(() => props.columns.map(withSorting))
  const columnChoice = useColumnChoice(props, hasFooter)

  const table = useTable({
    features: dataTableFeatures,
    get data() {
      return props.data
    },
    get columns() {
      return columns.value
    },
    sortDescFirst: false,
    getRowId: (row: TData, index: number) =>
      (row as { id?: string }).id ?? String(index),
    enableRowSelection: true,
    get manualPagination() {
      return props.totalItems !== undefined || props.hidePagination
    },
    get pageCount(): number | undefined {
      return props.totalItems === undefined
        ? undefined
        : Math.ceil(props.totalItems / pagination.value.pageSize)
    },
    onSortingChange: (updater) => {
      sorting.value = resolve(updater, sorting.value)
    },
    onColumnFiltersChange: (updater) => {
      columnFilters.value = resolve(updater, columnFilters.value)
    },
    onPaginationChange: (updater) => {
      pagination.value = resolve(updater, pagination.value)
    },
    onColumnVisibilityChange: (updater) => {
      const { visibility } = columnChoice
      visibility.value = resolve(updater, visibility.value)
    },
    onRowSelectionChange: (updater) => {
      rowSelection.value = resolve(updater, rowSelection.value)
      setTimeout(() => {
        const rows = table.getSelectedRowModel().flatRows
        emit(
          'selectionChange',
          rows.map((row) => row.original),
        )
      }, 0)
    },
    state: {
      get sorting() {
        return sorting.value
      },
      get columnFilters() {
        return columnFilters.value
      },
      get pagination() {
        return pagination.value
      },
      get rowSelection() {
        return rowSelection.value
      },
      get columnPinning() {
        return columnPinning.value
      },
      get columnVisibility() {
        return columnChoice.visibility.value
      },
    },
  })

  const total = computed(
    () => props.totalItems ?? table.getFilteredRowModel().rows.length,
  )
  const pagerVisible = computed(
    () =>
      !props.hidePagination &&
      total.value >
        Math.min(PAGINATION.DEFAULT_PAGE_SIZE, pagination.value.pageSize),
  )
  const countText = computed(() => {
    const label = props.itemLabel ?? 'data'
    const shown = table.getRowModel().rows.length
    if (shown === 0) return `0 ${label}`
    if (shown >= total.value) return `${total.value} ${label}`
    return `${shown} dari ${total.value} ${label}`
  })

  function setPage(page: number) {
    pagination.value = { ...pagination.value, pageIndex: page - 1 }
    emit('update:page', page)
  }

  function setPageSize(pageSize: number) {
    pagination.value = { pageIndex: 0, pageSize }
    emit('update:page-size', pageSize)
  }

  watch(
    () => props.columns.map(columnKey).join('|'),
    () => {
      sorting.value = []
    },
  )
  watch(
    () => props.page ?? 1,
    (page) => {
      pagination.value = { ...pagination.value, pageIndex: page - 1 }
    },
    { immediate: true },
  )
  watch(
    () => props.data.length,
    () => {
      if (props.totalItems !== undefined) return
      pagination.value = { ...pagination.value, pageIndex: 0 }
    },
  )
  watch(
    () => props.pageSize,
    (pageSize) => {
      if (pageSize === undefined) return
      pagination.value = { ...pagination.value, pageSize }
    },
  )
  watch(
    () => [props.data, props.totalItems] as const,
    ([rows, totalItems]) => {
      if (props.isLoading || rows.length > 0 || !totalItems) return
      const lastPage = Math.ceil(totalItems / pagination.value.pageSize)
      if (pagination.value.pageIndex >= lastPage) setPage(lastPage)
    },
  )

  return {
    table,
    columnChoice,
    sorting,
    columnFilters,
    pagination,
    total,
    pagerVisible,
    countText,
    setPage,
    setPageSize,
  }
}
