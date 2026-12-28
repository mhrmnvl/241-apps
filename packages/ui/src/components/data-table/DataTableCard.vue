<script setup lang="ts" generic="TData extends RowData">
import { computed, isVNode } from 'vue'
import { FlexRender } from '@tanstack/vue-table'
import type { RowData } from '@tanstack/vue-table'
import { Badge } from '@mts241alikhlash/ui/badge'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import ActiveBadge from '../ActiveBadge.vue'
import { columnLabel, mainColumn } from './columnChoice'
import { FIXED_COLUMNS, metaOf } from './columnSorting'
import type { TableCellOf, TableRowOf } from './types'

const BADGES: unknown[] = [Badge, ActiveBadge, TooltipProvider]

const props = defineProps<{ row: TableRowOf<TData> }>()

const parts = computed(() => {
  const cells = props.row.getAllCells()
  const main = mainColumn(cells.map((cell) => cell.column))
  const shown = cells.filter(
    (cell) =>
      !FIXED_COLUMNS.includes(cell.column.id) &&
      metaOf(cell.column.columnDef).mobile !== 'hide',
  )
  return {
    title: shown.find((cell) => cell.column === main),
    details: shown.filter((cell) => cell.column !== main),
    actions: cells.find((cell) => cell.column.id === 'actions'),
    select: cells.find((cell) => cell.column.id === 'select'),
  }
})

function isBadge(cell: TableCellOf<TData>): boolean {
  const { cell: render } = cell.column.columnDef
  const node: unknown =
    typeof render === 'function' ? render(cell.getContext()) : null
  return isVNode(node) && BADGES.includes(node.type)
}

function cellText(cell: TableCellOf<TData>): string | null {
  const { mobileValue } = metaOf(cell.column.columnDef)
  if (!mobileValue || isBadge(cell)) return null
  const value = mobileValue(cell.row.original)
  return value === null || value === undefined || value === ''
    ? '-'
    : String(value)
}
</script>

<template>
  <div
    v-if="parts.select"
    class="shrink-0 py-2 pl-3"
    @click.stop
  >
    <FlexRender
      :render="parts.select.column.columnDef.cell"
      :props="parts.select.getContext()"
    />
  </div>
  <div class="min-w-0 flex-1 space-y-0.5 py-2 pl-3 pr-2">
    <div
      v-if="parts.title || parts.actions"
      class="flex min-w-0 items-center justify-between gap-2"
    >
      <div
        v-if="parts.title"
        class="flex min-w-0 flex-wrap items-center gap-x-2 gap-y-1 font-medium"
      >
        <span class="min-w-0 break-words">
          <FlexRender
            :render="parts.title.column.columnDef.cell"
            :props="parts.title.getContext()"
          />
        </span>
      </div>
      <span v-else />
      <div
        v-if="parts.actions"
        class="shrink-0"
        @click.stop
      >
        <FlexRender
          :render="parts.actions.column.columnDef.cell"
          :props="parts.actions.getContext()"
        />
      </div>
    </div>
    <dl
      v-if="parts.details.length"
      class="grid grid-cols-[max-content_minmax(0,1fr)] gap-x-4 gap-y-0.5 text-control"
    >
      <template
        v-for="detail in parts.details"
        :key="detail.id"
      >
        <dt class="text-muted-foreground">
          {{ columnLabel(detail.column) ?? detail.column.id }}
        </dt>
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
</template>
