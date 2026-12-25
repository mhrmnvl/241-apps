<script setup lang="ts" generic="TData extends RowData, TValue = unknown">
import { PAGINATION } from '@mts241alikhlash/web-shared/constants/pagination'
import type {
  Cell,
  Column,
  ColumnDef,
  ColumnFiltersState,
  ColumnPinningState,
  Row,
  RowData,
  SortFn,
  SortingState,
} from '@tanstack/vue-table'
import type { ColumnMetaAlign } from '@mts241alikhlash/web-shared/types/vue-table'
import { FlexRender, useTable } from '@tanstack/vue-table'
import { computed, getCurrentInstance, ref, watch } from 'vue'
import { Button } from '@mts241alikhlash/ui/button'
import { dataTableFeatures } from './dataTableFeatures'
import type { DataTableFeatures } from './dataTableFeatures'

import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import {
  Table,
  TableBody,
  TableFooter,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from '@mts241alikhlash/ui/table'
import {
  Pagination,
  PaginationContent,
  PaginationEllipsis,
  PaginationFirst,
  PaginationItem,
  PaginationLast,
  PaginationNext,
  PaginationPrevious,
} from '@mts241alikhlash/ui/pagination'
import {
  ChevronDown,
  ChevronLeft,
  ChevronRight,
  ChevronsLeft,
  ChevronsRight,
  ChevronsUpDown,
  ChevronUp,
} from '@lucide/vue'
import SearchInput from './SearchInput.vue'
import { compareGrades } from '@mts241alikhlash/web-shared/utils/grade'

const props = withDefaults(
  defineProps<{
    columns: ColumnDef<DataTableFeatures, TData, TValue>[]
    data: TData[]
    totalItems?: number
    page?: number
    itemLabel?: string
    filterColumn?: string
    filterPlaceholder?: string
    hidePerPage?: boolean
    hidePagination?: boolean
    isLoading?: boolean
    pageSize?: number
    pinnedColumns?: { left?: string[]; right?: string[] }
    mobile?: 'table' | 'cards'
    rowClickable?: (row: TData) => boolean
    rowExpanded?: (row: TData) => boolean
    sort?: { id: string; desc: boolean } | null
  }>(),
  {
    page: 1,
    pageSize: PAGINATION.DEFAULT_PAGE_SIZE,
    mobile: 'table',
  },
)

const emit = defineEmits<{
  (e: 'selectionChange', rows: TData[]): void
  (e: 'update:page', page: number): void
  (e: 'update:page-size', pageSize: number): void
  (e: 'rowClick', row: TData): void
  (e: 'update:sort', sort: { id: string; desc: boolean } | null): void
}>()

const instance = getCurrentInstance()
const hasRowClickListener = computed(() =>
  Boolean(instance?.vnode.props?.onRowClick),
)

function isRowClickable(row: TData): boolean {
  if (!hasRowClickListener.value) return false
  return props.rowClickable ? props.rowClickable(row) : true
}

function handleRowClick(row: TData, event: MouseEvent): void {
  if (!isRowClickable(row)) return
  if (window.getSelection()?.toString().trim()) return
  const target = event.target as Element | null
  if (
    target?.closest(
      'a, button, input, select, textarea, [role="button"], [role="menuitem"], [data-row-click-ignore]',
    )
  ) {
    return
  }
  emit('rowClick', row)
}

const sorting = ref<SortingState>([])

const sortControlled = computed(() => props.sort !== undefined)

const holdsEveryRow = computed(
  () =>
    props.totalItems === undefined || props.totalItems === props.data.length,
)

function canSort(column: Column<DataTableFeatures, TData, unknown>): boolean {
  const sortable = (column.columnDef.meta as ColumnMetaAlign | undefined)
    ?.sortable
  if (sortable === false || ['no', 'select', 'actions'].includes(column.id)) {
    return false
  }
  if (sortControlled.value) return sortable === true
  return holdsEveryRow.value && column.getCanSort()
}

function sortState(
  column: Column<DataTableFeatures, TData, unknown>,
): 'asc' | 'desc' | false {
  if (sortControlled.value) {
    if (props.sort?.id !== column.id) return false
    return props.sort.desc ? 'desc' : 'asc'
  }
  return column.getIsSorted()
}

function ariaSort(
  column: Column<DataTableFeatures, TData, unknown>,
): 'ascending' | 'descending' | 'none' | undefined {
  if (!canSort(column)) return undefined
  const state = sortState(column)
  if (state === 'asc') return 'ascending'
  return state === 'desc' ? 'descending' : 'none'
}

function toggleSort(
  column: Column<DataTableFeatures, TData, unknown>,
  event: Event,
): void {
  if (!sortControlled.value) {
    column.getToggleSortingHandler()?.(event)
    return
  }
  const state = sortState(column)
  emit(
    'update:sort',
    state === false
      ? { id: column.id, desc: false }
      : state === 'asc'
        ? { id: column.id, desc: true }
        : null,
  )
}
const columnFilters = ref<ColumnFiltersState>([])
const rowSelection = ref({})
const columnPinning = computed<ColumnPinningState>(() =>
  props.pinnedColumns
    ? {
        start: props.pinnedColumns.left ?? [],
        end: props.pinnedColumns.right ?? [],
      }
    : { start: [], end: ['actions'] },
)

const pagination = ref({
  pageIndex: 0,
  pageSize: props.pageSize,
})

const sortCollator = new Intl.Collator('id', { numeric: true })

const NEVER_SORTED = ['no', 'select', 'actions']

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

function sortValueOf(column: ColumnDef<DataTableFeatures, TData, unknown>) {
  const meta = column.meta as
    | {
        sortValue?: (row: never) => string | number | null | undefined
        mobileValue?: (row: never) => string | number | null | undefined
      }
    | undefined
  return meta?.sortValue ?? meta?.mobileValue
}

const gradeSortingFn: SortFn<DataTableFeatures, TData> = (
  left,
  right,
  columnId,
) =>
  compareGrades(
    String(left.getValue(columnId) ?? ''),
    String(right.getValue(columnId) ?? ''),
  )

const textSortingFn: SortFn<DataTableFeatures, TData> = (
  left,
  right,
  columnId,
) =>
  compareSortText(
    String(left.getValue(columnId) ?? ''),
    String(right.getValue(columnId) ?? ''),
  )

const tableColumns = computed<ColumnDef<DataTableFeatures, TData, unknown>[]>(
  () =>
    props.columns.map(
      (source): ColumnDef<DataTableFeatures, TData, unknown> => {
        const column = source as ColumnDef<DataTableFeatures, TData, unknown>
        const key = (column as { id?: string }).id
        if (key === 'actions') {
          return column.size === undefined
            ? ({ ...column, size: ACTIONS_WIDTH } as ColumnDef<
                DataTableFeatures,
                TData,
                unknown
              >)
            : column
        }
        if (
          'columns' in column ||
          (key !== undefined && NEVER_SORTED.includes(key))
        ) {
          return column
        }
        const grade =
          (column.meta as ColumnMetaAlign | undefined)?.sortKind === 'grade'
        if ('accessorKey' in column || 'accessorFn' in column) {
          return grade
            ? ({ ...column, sortFn: gradeSortingFn } as ColumnDef<
                DataTableFeatures,
                TData,
                unknown
              >)
            : column
        }
        const read = sortValueOf(column)
        if (!read) return column
        return {
          ...column,
          accessorFn: (row: TData) => read(row as never) ?? '',
          sortFn: grade ? gradeSortingFn : textSortingFn,
        } as ColumnDef<DataTableFeatures, TData, unknown>
      },
    ),
)

watch(
  () => props.columns.map((column) => (column as { id?: string }).id).join('|'),
  () => {
    sorting.value = []
  },
)

const table = useTable({
  features: dataTableFeatures,
  get data() {
    return props.data
  },
  get columns() {
    return tableColumns.value
  },
  sortDescFirst: false,
  getRowId: (row: TData, index: number) =>
    (row as { id?: string }).id ?? String(index),
  enableRowSelection: true,
  get manualPagination() {
    return props.totalItems !== undefined || props.hidePagination
  },
  get pageCount(): number | undefined {
    if (props.totalItems !== undefined) {
      return Math.ceil(props.totalItems / pagination.value.pageSize)
    }
    return undefined
  },
  onSortingChange: (updaterOrValue) => {
    sorting.value =
      typeof updaterOrValue === 'function'
        ? updaterOrValue(sorting.value)
        : updaterOrValue
  },
  onColumnFiltersChange: (updaterOrValue) => {
    columnFilters.value =
      typeof updaterOrValue === 'function'
        ? updaterOrValue(columnFilters.value)
        : updaterOrValue
  },
  onPaginationChange: (updaterOrValue) => {
    pagination.value =
      typeof updaterOrValue === 'function'
        ? updaterOrValue(pagination.value)
        : updaterOrValue
  },
  onRowSelectionChange: (updaterOrValue) => {
    rowSelection.value =
      typeof updaterOrValue === 'function'
        ? updaterOrValue(rowSelection.value)
        : updaterOrValue
    setTimeout(() => {
      emit(
        'selectionChange',
        table
          .getSelectedRowModel()
          .flatRows.map((r: Row<DataTableFeatures, TData>) => r.original),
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
  },
})

function pinClass(
  column: Column<DataTableFeatures, TData, unknown>,
  part: 'header' | 'cell',
) {
  const side = column.getIsPinned()
  if (!side) return null
  const base =
    part === 'header' ? 'sticky z-10 bg-table-header' : 'sticky z-10 bg-inherit'
  if (side === 'end') {
    if (!column.getIsFirstColumn('end')) return base
    return part === 'header'
      ? `${base} border-l border-border shadow-[-4px_0_8px_-2px_rgba(0,0,0,0.10)]`
      : `${base} border-l border-border shadow-[-6px_0_10px_-2px_rgba(0,0,0,0.15)]`
  }
  if (!column.getIsLastColumn('start')) return base
  return part === 'header'
    ? `${base} border-r border-border shadow-[4px_0_8px_-2px_rgba(0,0,0,0.10)]`
    : `${base} border-r border-border shadow-[6px_0_10px_-2px_rgba(0,0,0,0.15)]`
}

function pinStyle(column: Column<DataTableFeatures, TData, unknown>) {
  const side = column.getIsPinned()
  if (!side) {
    if (!(column.columnDef.meta as ColumnMetaAlign | undefined)?.fixed)
      return undefined
    const width = `${column.getSize()}px`
    return { width, minWidth: width, maxWidth: width }
  }
  const offset =
    side === 'start'
      ? { left: `${column.getStart('start')}px` }
      : { right: `${column.getAfter('end')}px` }
  if (!props.pinnedColumns) return offset
  const size = `${column.getSize()}px`
  return { ...offset, width: size, minWidth: size }
}

const showFilterInput = computed(() => Boolean(props.filterColumn))
const filterColumnKey = computed(() => props.filterColumn ?? 'name')
const filterPlaceholder = computed(() => props.filterPlaceholder ?? 'Cari data')
const filterValue = computed(
  () =>
    (columnFilters.value.find((f) => f.id === filterColumnKey.value)
      ?.value as string) ?? '',
)
const totalItemCount = computed(
  () => props.totalItems ?? table.getFilteredRowModel().rows.length,
)
const pagerVisible = computed(
  () =>
    !props.hidePagination &&
    (totalItemCount.value > PAGINATION.DEFAULT_PAGE_SIZE ||
      totalItemCount.value > pagination.value.pageSize),
)
const itemLabel = computed(() => props.itemLabel ?? 'data')

watch(
  () => props.page,
  (newPage) => {
    if (newPage !== undefined) {
      pagination.value = {
        ...pagination.value,
        pageIndex: newPage - 1,
      }
    }
  },
  { immediate: true },
)

watch(
  () => props.data.length,
  () => {
    if (props.totalItems === undefined) {
      pagination.value = {
        ...pagination.value,
        pageIndex: 0,
      }
    }
  },
)

watch(
  () => props.pageSize,
  (newSize) => {
    if (newSize !== undefined) {
      pagination.value = {
        ...pagination.value,
        pageSize: newSize,
      }
    }
  },
)

const setPage = (val: number) => {
  pagination.value = {
    ...pagination.value,
    pageIndex: val - 1,
  }
  emit('update:page', val)
}

const setPageSize = (size: number) => {
  pagination.value = {
    pageIndex: 0,
    pageSize: size,
  }
  emit('update:page-size', size)
}

watch(
  () => [props.data, props.totalItems] as const,
  ([rows, total]) => {
    if (props.isLoading || rows.length > 0 || !total) return
    const lastPage = Math.ceil(total / pagination.value.pageSize)
    if (pagination.value.pageIndex >= lastPage) setPage(lastPage)
  },
)

interface MobileMeta {
  mobile?: 'hide' | 'title'
  mobileLabel?: string
  mobileValue?: (row: never) => string | number | null | undefined
  strong?: boolean
}

const MOBILE_SKIPPED = new Set(['select', 'no', 'actions'])

function mobileMeta(cell: Cell<DataTableFeatures, TData, unknown>) {
  return (cell.column.columnDef.meta ?? {}) as MobileMeta
}

function cardParts(row: Row<DataTableFeatures, TData>) {
  const cells = row.getVisibleCells()
  const usable = cells.filter(
    (cell) =>
      !MOBILE_SKIPPED.has(cell.column.id) && mobileMeta(cell).mobile !== 'hide',
  )
  const title =
    usable.find((cell) => mobileMeta(cell).mobile === 'title') ??
    usable.find((cell) => mobileMeta(cell).strong) ??
    usable[0]
  const rest = usable.filter((cell) => cell !== title)
  return {
    title,
    details: rest,
    actions: cells.find((cell) => cell.column.id === 'actions'),
    select: cells.find((cell) => cell.column.id === 'select'),
  }
}

function truncateTitle(cell: Cell<DataTableFeatures, TData, unknown>) {
  const meta = cell.column.columnDef.meta as ColumnMetaAlign | undefined
  if (meta?.title) return meta.title(cell.row.original as never) ?? undefined
  return undefined
}

function cellLabel(cell: Cell<DataTableFeatures, TData, unknown>) {
  const label = mobileMeta(cell).mobileLabel
  if (label) return label
  const header = cell.column.columnDef.header
  return typeof header === 'string' ? header : cell.column.id
}

function cellText(
  cell: Cell<DataTableFeatures, TData, unknown>,
): string | null {
  const read = mobileMeta(cell).mobileValue
  if (!read) return null
  const value = (read as (row: TData) => string | number | null | undefined)(
    cell.row.original,
  )
  return value === null || value === undefined || value === ''
    ? '-'
    : String(value)
}

const countText = computed(() => {
  const total = totalItemCount.value
  const shown = table.getRowModel().rows.length
  if (shown === 0) return `0 ${itemLabel.value}`
  if (shown >= total) return `${total} ${itemLabel.value}`
  return `${shown} dari ${total} ${itemLabel.value}`
})

const pageNumber = computed(() => pagination.value.pageIndex + 1)
const pageTotal = computed(() => Math.max(table.getPageCount(), 1))

defineExpose({ table })
</script>

<template>
  <div class="flex flex-col gap-3">
    <div
      v-if="
        showFilterInput ||
        $slots['header-left'] ||
        $slots['header-right'] ||
        $slots.filters
      "
      :class="[
        'w-full flex-col gap-3 sm:flex-row sm:flex-wrap sm:items-end sm:justify-between',
        mobile === 'cards' ? 'hidden md:flex' : 'flex',
      ]"
    >
      <div
        v-if="$slots['header-left'] || $slots.filters"
        class="flex items-end gap-2"
      >
        <div
          v-if="$slots.filters"
          class="flex items-end sm:gap-0 sm:[&>*:not(:first-child)]:-ml-px sm:[&>*:not(:first-child)_:is(button,input)]:rounded-l-none sm:[&>*:not(:last-child)_:is(button,input)]:rounded-r-none sm:[&>*:focus-within]:z-10"
        >
          <slot name="filters" />
        </div>
        <slot name="header-left" />
      </div>
      <div class="flex items-end gap-2 w-full sm:w-auto sm:ml-auto justify-end">
        <slot name="header-right">
          <SearchInput
            v-if="showFilterInput"
            :label="filterPlaceholder"
            :model-value="filterValue"
            @update:model-value="
              table.getColumn(filterColumnKey)?.setFilterValue($event)
            "
          />
        </slot>
      </div>
    </div>

    <div
      v-if="
        mobile === 'cards' &&
        (showFilterInput ||
          $slots['header-left'] ||
          $slots['header-right'] ||
          $slots.filters ||
          $slots['mobile-toolbar'] ||
          $slots['mobile-filter'] ||
          $slots['mobile-chips'])
      "
      class="flex flex-col gap-2 md:hidden"
    >
      <div
        v-if="
          $slots.filters &&
          !$slots['mobile-filter'] &&
          !$slots['mobile-toolbar']
        "
        class="flex flex-wrap items-end gap-2 [&>*]:grow"
      >
        <slot name="filters" />
      </div>
      <div
        v-if="
          showFilterInput ||
          $slots['header-right'] ||
          $slots['mobile-filter'] ||
          $slots['mobile-toolbar'] ||
          (!hidePerPage && pagerVisible)
        "
        class="flex items-center gap-2"
      >
        <div
          v-if="!hidePerPage && pagerVisible"
          class="flex shrink-0 items-center gap-1.5"
        >
          <Select
            :model-value="String(pagination.pageSize)"
            @update:model-value="(val) => setPageSize(Number(val))"
          >
            <SelectTrigger
              class="h-[var(--control-h-md,2rem)] data-[size=default]:h-[var(--control-h-md,2rem)] w-fit justify-center px-2.5 [&>svg]:hidden"
            >
              <SelectValue :placeholder="String(pagination.pageSize)" />
            </SelectTrigger>
            <SelectContent>
              <SelectItem
                v-for="size in PAGINATION.PAGE_SIZE_OPTIONS"
                :key="size"
                :value="String(size)"
              >
                {{ size }}
              </SelectItem>
            </SelectContent>
          </Select>
          <span class="text-xs text-muted-foreground whitespace-nowrap"
            >baris</span
          >
        </div>
        <div
          v-if="$slots['mobile-filter']"
          class="shrink-0"
        >
          <slot name="mobile-filter" />
        </div>
        <div
          v-if="
            showFilterInput ||
            $slots['header-right'] ||
            $slots['mobile-toolbar']
          "
          class="min-w-0 flex-1"
        >
          <slot name="mobile-toolbar">
            <slot name="header-right">
              <SearchInput
                :label="filterPlaceholder"
                :model-value="filterValue"
                @update:model-value="
                  table.getColumn(filterColumnKey)?.setFilterValue($event)
                "
              />
            </slot>
          </slot>
        </div>
      </div>
      <div
        v-if="$slots['header-left']"
        class="flex items-center gap-2"
      >
        <slot name="header-left" />
      </div>
      <slot name="mobile-chips" />
    </div>

    <div
      :class="[
        'border rounded-md bg-card overflow-x-auto',
        mobile === 'cards' && 'hidden md:block',
      ]"
    >
      <Table>
        <TableHeader>
          <TableRow
            v-for="headerGroup in table.getHeaderGroups()"
            :key="headerGroup.id"
            class="bg-table-header hover:bg-table-header"
          >
            <TableHead
              v-for="header in headerGroup.headers"
              :key="header.id"
              class="px-4"
              :style="pinStyle(header.column)"
              :aria-sort="ariaSort(header.column)"
              :class="[
                pinClass(header.column, 'header'),
                {
                  'w-[1%] whitespace-nowrap text-center':
                    header.column.id === 'actions',
                  'w-full max-w-0 overflow-hidden': (
                    header.column.columnDef.meta as ColumnMetaAlign
                  )?.truncate,
                  'w-[50px] px-4 text-center': ['no', 'select'].includes(
                    header.column.id,
                  ),
                  'text-center':
                    (header.column.columnDef.meta as ColumnMetaAlign)?.align ===
                    'center',
                  'text-right':
                    (header.column.columnDef.meta as ColumnMetaAlign)?.align ===
                    'right',
                  'text-left':
                    (header.column.columnDef.meta as ColumnMetaAlign)?.align ===
                    'left',
                },
              ]"
            >
              <button
                v-if="!header.isPlaceholder && canSort(header.column)"
                type="button"
                class="group -mx-1.5 flex w-[calc(100%+0.75rem)] items-center gap-2 px-1.5 py-0.5 font-inherit rounded-sm outline-none hover:text-foreground focus-visible:bg-foreground/10 focus-visible:text-foreground"
                @click="toggleSort(header.column, $event)"
              >
                <span
                  class="min-w-0 flex-1"
                  :class="{
                    'text-center':
                      (header.column.columnDef.meta as ColumnMetaAlign)
                        ?.align === 'center',
                    'text-right':
                      (header.column.columnDef.meta as ColumnMetaAlign)
                        ?.align === 'right',
                    'text-left':
                      !(header.column.columnDef.meta as ColumnMetaAlign)
                        ?.align ||
                      (header.column.columnDef.meta as ColumnMetaAlign)
                        ?.align === 'left',
                  }"
                >
                  <FlexRender
                    :render="header.column.columnDef.header"
                    :props="header.getContext()"
                  />
                </span>
                <ChevronUp
                  v-if="sortState(header.column) === 'asc'"
                  class="size-3 shrink-0"
                />
                <ChevronDown
                  v-else-if="sortState(header.column) === 'desc'"
                  class="size-3 shrink-0"
                />
                <ChevronsUpDown
                  v-else
                  class="size-3 shrink-0 opacity-40"
                />
              </button>
              <FlexRender
                v-else-if="!header.isPlaceholder"
                :render="header.column.columnDef.header"
                :props="header.getContext()"
              />
            </TableHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          <template v-if="isLoading">
            <TableRow
              v-for="i in 5"
              :key="i"
              :class="i % 2 === 1 ? 'bg-card' : 'bg-table-stripe'"
            >
              <TableCell
                v-for="j in columns.length"
                :key="j"
                class="px-4 py-1"
              >
                <Skeleton class="h-[var(--control-h-sm,1.5rem)] w-full" />
              </TableCell>
            </TableRow>
          </template>
          <template v-else-if="table.getRowModel().rows?.length">
            <template
              v-for="(row, index) in table.getRowModel().rows"
              :key="row.id"
            >
              <TableRow
                :class="[
                  index % 2 === 0
                    ? 'bg-card hover:bg-table-stripe-hover'
                    : 'bg-table-stripe hover:bg-table-stripe-hover',
                  isRowClickable(row.original) && 'cursor-pointer',
                ]"
                @click="handleRowClick(row.original, $event)"
              >
                <TableCell
                  v-for="cell in row.getVisibleCells()"
                  :key="cell.id"
                  class="px-4 py-1"
                  :style="pinStyle(cell.column)"
                  :class="[
                    pinClass(cell.column, 'cell'),
                    {
                      'w-[1%] whitespace-nowrap text-center':
                        cell.column.id === 'actions',
                      'w-full max-w-0 overflow-hidden': (
                        cell.column.columnDef.meta as ColumnMetaAlign
                      )?.truncate,
                      'w-[50px] px-4 text-center': ['no', 'select'].includes(
                        cell.column.id,
                      ),
                      'text-center':
                        (cell.column.columnDef.meta as ColumnMetaAlign)
                          ?.align === 'center',
                      'text-right':
                        (cell.column.columnDef.meta as ColumnMetaAlign)
                          ?.align === 'right',
                      'text-left':
                        (cell.column.columnDef.meta as ColumnMetaAlign)
                          ?.align === 'left',
                      'font-medium': (
                        cell.column.columnDef.meta as { strong?: boolean }
                      )?.strong,
                    },
                  ]"
                  @click="
                    ['actions', 'select'].includes(cell.column.id) &&
                    $event.stopPropagation()
                  "
                >
                  <div
                    :class="[
                      'w-full min-w-0',
                      (cell.column.columnDef.meta as ColumnMetaAlign)
                        ?.truncate && 'truncate',
                    ]"
                    :title="truncateTitle(cell)"
                  >
                    <template
                      v-if="
                        cell.column.id === 'no' &&
                        !sortControlled &&
                        sorting.length > 0
                      "
                    >
                      {{
                        pagination.pageIndex * pagination.pageSize + index + 1
                      }}
                    </template>
                    <FlexRender
                      v-else
                      :render="cell.column.columnDef.cell"
                      :props="cell.getContext()"
                    />
                  </div>
                </TableCell>
              </TableRow>
              <TableRow
                v-if="rowExpanded?.(row.original)"
                :class="index % 2 === 0 ? 'bg-card' : 'bg-table-stripe'"
              >
                <TableCell
                  :colspan="row.getVisibleCells().length"
                  class="p-2"
                >
                  <slot
                    name="expanded"
                    :row="row.original"
                  />
                </TableCell>
              </TableRow>
            </template>
          </template>
          <template v-else>
            <TableRow>
              <TableCell
                :colspan="columns.length"
                class="h-24 text-center text-control text-muted-foreground"
              >
                <slot name="empty">Tidak ada data.</slot>
              </TableCell>
            </TableRow>
          </template>
        </TableBody>
        <TableFooter v-if="$slots.footer">
          <slot name="footer" />
        </TableFooter>
      </Table>
    </div>

    <div
      v-if="mobile === 'cards'"
      data-slot="data-table-cards"
      class="md:hidden"
    >
      <div
        v-if="isLoading"
        class="divide-y rounded-md border bg-card"
      >
        <div
          v-for="i in 4"
          :key="i"
          :class="[
            'space-y-1.5 px-3 py-2.5',
            i % 2 === 1 ? 'bg-card' : 'bg-table-stripe',
          ]"
        >
          <Skeleton class="h-4 w-2/3" />
          <Skeleton class="h-3 w-1/2" />
        </div>
      </div>
      <ul
        v-else-if="table.getRowModel().rows.length"
        class="divide-y rounded-md border bg-card"
      >
        <li
          v-for="(row, index) in table.getRowModel().rows"
          :key="row.id"
          :class="[
            'flex min-w-0 items-start',
            index % 2 === 0
              ? 'bg-card hover:bg-table-stripe-hover'
              : 'bg-table-stripe hover:bg-table-stripe-hover',
            isRowClickable(row.original) && 'cursor-pointer',
          ]"
          @click="handleRowClick(row.original, $event)"
        >
          <div
            v-if="cardParts(row).select"
            class="shrink-0 py-2 pl-3"
            @click.stop
          >
            <FlexRender
              :render="cardParts(row).select!.column.columnDef.cell"
              :props="cardParts(row).select!.getContext()"
            />
          </div>
          <div class="min-w-0 flex-1 space-y-0.5 py-2 pl-3 pr-2">
            <div
              v-if="cardParts(row).title || cardParts(row).actions"
              class="flex min-w-0 items-center justify-between gap-2"
            >
              <div
                v-if="cardParts(row).title"
                class="flex min-w-0 flex-wrap items-center gap-x-2 gap-y-1 font-medium"
              >
                <span class="min-w-0 break-words">
                  <FlexRender
                    :render="cardParts(row).title!.column.columnDef.cell"
                    :props="cardParts(row).title!.getContext()"
                  />
                </span>
              </div>
              <span v-else />
              <div
                v-if="cardParts(row).actions"
                class="shrink-0"
                @click.stop
              >
                <FlexRender
                  :render="cardParts(row).actions!.column.columnDef.cell"
                  :props="cardParts(row).actions!.getContext()"
                />
              </div>
            </div>
            <dl
              v-if="cardParts(row).details.length"
              class="grid grid-cols-[max-content_minmax(0,1fr)] gap-x-4 gap-y-0.5 text-control"
            >
              <template
                v-for="detail in cardParts(row).details"
                :key="detail.id"
              >
                <dt class="text-muted-foreground">{{ cellLabel(detail) }}</dt>
                <dd class="min-w-0 break-words text-right">
                  <template v-if="cellText(detail) !== null">{{
                    cellText(detail)
                  }}</template>
                  <FlexRender
                    v-else
                    :render="detail.column.columnDef.cell"
                    :props="detail.getContext()"
                  />
                </dd>
              </template>
            </dl>
          </div>
        </li>
      </ul>
      <div
        v-else
        class="rounded-md border p-4 text-center text-control text-muted-foreground"
      >
        <slot name="empty">Tidak ada data.</slot>
      </div>
      <div
        v-if="pagerVisible"
        class="mt-2.5 flex items-center justify-between gap-2"
      >
        <p class="text-control text-muted-foreground">
          {{ countText }}
        </p>
        <div
          v-if="pageTotal > 1"
          class="flex items-center gap-1"
        >
          <Button
            variant="outline"
            size="icon"
            aria-label="Halaman sebelumnya"
            :disabled="pageNumber <= 1"
            @click="setPage(pageNumber - 1)"
          >
            <ChevronLeft />
          </Button>
          <span class="px-1 text-control text-muted-foreground">
            {{ pageNumber }} / {{ pageTotal }}
          </span>
          <Button
            variant="outline"
            size="icon"
            aria-label="Halaman berikutnya"
            :disabled="pageNumber >= pageTotal"
            @click="setPage(pageNumber + 1)"
          >
            <ChevronRight />
          </Button>
        </div>
      </div>
    </div>

    <div
      v-if="pagerVisible"
      :class="[
        'grid-cols-1 items-center gap-3 px-2 lg:grid-cols-[1fr_auto_1fr]',
        mobile === 'cards' ? 'hidden md:grid' : 'grid',
      ]"
    >
      <div
        v-if="!hidePerPage"
        class="flex items-center justify-center gap-2 shrink-0 lg:col-start-1 lg:row-start-1 lg:justify-start"
      >
        <Select
          :model-value="String(pagination.pageSize)"
          @update:model-value="(val) => setPageSize(Number(val))"
        >
          <SelectTrigger
            class="h-[var(--control-h-md,2rem)] data-[size=default]:h-[var(--control-h-md,2rem)] w-fit justify-center px-2.5 [&>svg]:hidden"
          >
            <SelectValue :placeholder="String(pagination.pageSize)" />
          </SelectTrigger>
          <SelectContent side="top">
            <SelectItem
              v-for="size in PAGINATION.PAGE_SIZE_OPTIONS"
              :key="size"
              :value="String(size)"
            >
              {{ size }}
            </SelectItem>
          </SelectContent>
        </Select>
        <span class="text-xs text-muted-foreground whitespace-nowrap"
          >baris per halaman</span
        >
      </div>
      <div
        class="text-center lg:col-start-3 lg:row-start-1 lg:text-right text-control text-muted-foreground"
      >
        Menampilkan {{ countText }}
      </div>
      <div
        class="order-first flex justify-center lg:order-none lg:col-start-2 lg:row-start-1"
      >
        <Pagination
          v-if="table.getPageCount() > 1"
          :page="pagination.pageIndex + 1"
          :items-per-page="pagination.pageSize"
          :total="totalItemCount"
          :sibling-count="1"
          :show-edges="false"
          class="mx-0 w-auto"
          @update:page="setPage"
        >
          <PaginationContent
            v-slot="{ items }"
            class="flex items-center gap-1"
          >
            <PaginationFirst
              size="icon"
              class="size-[var(--control-h-md,2rem)] p-0 sm:px-0"
            >
              <ChevronsLeft class="size-[var(--icon-control,0.875rem)]" />
            </PaginationFirst>
            <PaginationPrevious
              size="icon"
              class="size-[var(--control-h-md,2rem)] p-0 sm:px-0"
            >
              <ChevronLeft class="size-[var(--icon-control,0.875rem)]" />
            </PaginationPrevious>

            <template
              v-for="(item, index) in items"
              :key="index"
            >
              <PaginationItem
                v-if="item.type === 'page'"
                :value="item.value"
                :is-active="item.value === pagination.pageIndex + 1"
                class="size-[var(--control-h-md,2rem)]"
              >
                {{ item.value }}
              </PaginationItem>
              <PaginationEllipsis
                v-else
                :index="index"
                class="size-[var(--control-h-md,2rem)]"
              />
            </template>

            <PaginationNext
              size="icon"
              class="size-[var(--control-h-md,2rem)] p-0 sm:px-0"
            >
              <ChevronRight class="size-[var(--icon-control,0.875rem)]" />
            </PaginationNext>
            <PaginationLast
              size="icon"
              class="size-[var(--control-h-md,2rem)] p-0 sm:px-0"
            >
              <ChevronsRight class="size-[var(--icon-control,0.875rem)]" />
            </PaginationLast>
          </PaginationContent>
        </Pagination>
      </div>
    </div>
  </div>
</template>
