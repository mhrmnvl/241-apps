<script setup lang="ts" generic="TData extends RowData">
import { getCurrentInstance, useSlots } from 'vue'
import type { RowData } from '@tanstack/vue-table'
import { PAGINATION } from '@mts241alikhlash/web-shared/constants/pagination'
import DataTableCards from './data-table/DataTableCards.vue'
import DataTableGrid from './data-table/DataTableGrid.vue'
import DataTablePager from './data-table/DataTablePager.vue'
import DataTableToolbar from './data-table/DataTableToolbar.vue'
import type { DataTableEmits, DataTableProps } from './data-table/types'
import { useColumnSort } from './data-table/useColumnSort'
import { useDataTable } from './data-table/useDataTable'

const props = withDefaults(defineProps<DataTableProps<TData>>(), {
  page: 1,
  pageSize: PAGINATION.DEFAULT_PAGE_SIZE,
  mobile: 'table',
  filterPlaceholder: 'Cari data',
})

const emit = defineEmits<DataTableEmits<TData>>()

const INTERACTIVE =
  'a, button, input, select, textarea, [role="button"], [role="menuitem"], [data-row-click-ignore]'

const TOOLBAR_SLOTS = [
  'search',
  'filters',
  'mobile-filter',
  'mobile-chips',
  'actions',
] as const

const slots = useSlots()
const state = useDataTable(props, emit, () => Boolean(slots.footer))
const sort = useColumnSort(props, emit)
const { pagerVisible } = state

const instance = getCurrentInstance()

function isRowClickable(row: TData): boolean {
  if (!instance?.vnode.props?.onRowClick) return false
  return props.rowClickable ? props.rowClickable(row) : true
}

function openRow(row: TData, event: MouseEvent): void {
  if (!isRowClickable(row)) return
  if (window.getSelection()?.toString().trim()) return
  if ((event.target as Element | null)?.closest(INTERACTIVE)) return
  emit('rowClick', row)
}
</script>

<template>
  <div class="flex flex-col gap-3">
    <DataTableToolbar
      :state="state"
      :mobile="mobile"
      :filter-column="filterColumn"
      :filter-placeholder="filterPlaceholder"
      :hide-per-page="hidePerPage"
      :item-label="itemLabel"
      :active-filters="activeFilters"
    >
      <template
        v-for="name in TOOLBAR_SLOTS.filter((slot) => $slots[slot])"
        :key="name"
        #[name]
      >
        <slot :name="name" />
      </template>
    </DataTableToolbar>

    <div
      class="border rounded-md bg-card overflow-x-auto"
      :class="mobile === 'cards' && 'hidden md:block'"
    >
      <DataTableGrid
        :state="state"
        :sort="sort"
        :has-fixed-pins="Boolean(pinnedColumns)"
        :is-loading="isLoading"
        :is-row-clickable="isRowClickable"
        :row-expanded="rowExpanded"
        @row-click="openRow"
      >
        <template #expanded="{ row }">
          <slot
            name="expanded"
            :row="row"
          />
        </template>
        <template #empty>
          <slot name="empty">Tidak ada data.</slot>
        </template>
        <template
          v-if="$slots.footer"
          #footer
        >
          <slot name="footer" />
        </template>
      </DataTableGrid>
    </div>

    <DataTableCards
      v-if="mobile === 'cards'"
      class="md:hidden"
      :state="state"
      :is-loading="isLoading"
      :is-row-clickable="isRowClickable"
      @row-click="openRow"
    >
      <template #empty>
        <slot name="empty">Tidak ada data.</slot>
      </template>
    </DataTableCards>

    <DataTablePager
      v-if="pagerVisible"
      :class="mobile === 'cards' ? 'hidden md:grid' : 'grid'"
      :state="state"
      :hide-per-page="hidePerPage"
    />
  </div>
</template>
