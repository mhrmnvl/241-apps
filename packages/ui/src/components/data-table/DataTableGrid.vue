<script setup lang="ts" generic="TData extends RowData">
import { FlexRender } from '@tanstack/vue-table'
import type { RowData } from '@tanstack/vue-table'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import {
  Table,
  TableBody,
  TableCell,
  TableFooter,
  TableHeader,
  TableRow,
} from '@mts241alikhlash/ui/table'
import { columnClass, columnStyle, rowClass } from './columnLayout'
import { metaOf } from './columnSorting'
import DataTableHeadCell from './DataTableHeadCell.vue'
import type { useColumnSort } from './useColumnSort'
import type { useDataTable } from './useDataTable'

defineProps<{
  state: ReturnType<typeof useDataTable<TData>>
  sort: ReturnType<typeof useColumnSort<TData>>
  hasFixedPins: boolean
  isLoading?: boolean
  isRowClickable: (row: TData) => boolean
  rowExpanded?: (row: TData) => boolean
}>()

const emit = defineEmits<{ rowClick: [row: TData, event: MouseEvent] }>()

defineSlots<{
  expanded?: (scope: { row: TData }) => unknown
  empty?: () => unknown
  footer?: () => unknown
}>()

function keepInCell(columnId: string, event: MouseEvent) {
  if (['actions', 'select'].includes(columnId)) event.stopPropagation()
}
</script>

<template>
  <Table>
    <TableHeader>
      <TableRow
        v-for="headerGroup in state.table.getHeaderGroups()"
        :key="headerGroup.id"
        class="bg-table-header hover:bg-table-header"
      >
        <DataTableHeadCell
          v-for="header in headerGroup.headers"
          :key="header.id"
          :header="header"
          :sort="sort"
          :has-fixed-pins="hasFixedPins"
        />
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
            v-for="j in state.table.getVisibleLeafColumns().length"
            :key="j"
            class="px-4 py-1"
          >
            <Skeleton class="h-[var(--control-h-sm,1.5rem)] w-full" />
          </TableCell>
        </TableRow>
      </template>
      <template v-else-if="state.table.getRowModel().rows.length">
        <template
          v-for="(row, index) in state.table.getRowModel().rows"
          :key="row.id"
        >
          <TableRow
            :class="rowClass(index, isRowClickable(row.original))"
            @click="emit('rowClick', row.original, $event)"
          >
            <TableCell
              v-for="cell in row.getVisibleCells()"
              :key="cell.id"
              class="px-4 py-1"
              :style="columnStyle(cell.column, hasFixedPins)"
              :class="[
                columnClass(cell.column, 'cell'),
                metaOf(cell.column.columnDef).strong && 'font-medium',
              ]"
              @click="keepInCell(cell.column.id, $event)"
            >
              <div
                :class="[
                  'w-full min-w-0',
                  metaOf(cell.column.columnDef).truncate && 'truncate',
                ]"
                :title="
                  metaOf(cell.column.columnDef).title?.(row.original) ??
                  undefined
                "
              >
                <template
                  v-if="
                    cell.column.id === 'no' &&
                    !sort.isControlled.value &&
                    state.sorting.value.length > 0
                  "
                >
                  {{
                    state.pagination.value.pageIndex *
                      state.pagination.value.pageSize +
                    index +
                    1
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
      <TableRow v-else>
        <TableCell
          :colspan="state.table.getVisibleLeafColumns().length"
          class="h-24 text-center text-control text-muted-foreground"
        >
          <slot name="empty">Tidak ada data.</slot>
        </TableCell>
      </TableRow>
    </TableBody>
    <TableFooter v-if="$slots.footer">
      <slot name="footer" />
    </TableFooter>
  </Table>
</template>
