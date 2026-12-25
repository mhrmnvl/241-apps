<script setup lang="ts" generic="TData extends RowData">
import { computed, getCurrentInstance } from 'vue'
import type { RowData } from '@tanstack/vue-table'
import { PAGINATION } from '@mts241alikhlash/web-shared/constants/pagination'
import DataTableCards from './data-table/DataTableCards.vue'
import DataTableGrid from './data-table/DataTableGrid.vue'
import DataTablePager from './data-table/DataTablePager.vue'
import PageSizeSelect from './data-table/PageSizeSelect.vue'
import type { DataTableEmits, DataTableProps } from './data-table/types'
import { useColumnSort } from './data-table/useColumnSort'
import { useDataTable } from './data-table/useDataTable'
import SearchInput from './SearchInput.vue'

const props = withDefaults(defineProps<DataTableProps<TData>>(), {
  page: 1,
  pageSize: PAGINATION.DEFAULT_PAGE_SIZE,
  mobile: 'table',
  filterPlaceholder: 'Cari data',
})

const emit = defineEmits<DataTableEmits<TData>>()

const INTERACTIVE =
  'a, button, input, select, textarea, [role="button"], [role="menuitem"], [data-row-click-ignore]'

const state = useDataTable(props, emit)
const sort = useColumnSort(props, emit)
const { columnFilters, pagerVisible, pagination, setPageSize, table } = state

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

const search = computed({
  get: () => {
    const text = columnFilters.value.find(
      ({ id }) => id === props.filterColumn,
    )?.value
    return typeof text === 'string' ? text : ''
  },
  set: (text) => {
    if (props.filterColumn)
      table.getColumn(props.filterColumn)?.setFilterValue(text)
  },
})
</script>

<template>
  <div class="flex flex-col gap-3">
    <div
      v-if="
        filterColumn ||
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
            v-if="filterColumn"
            v-model="search"
            :label="filterPlaceholder"
          />
        </slot>
      </div>
    </div>

    <div
      v-if="
        mobile === 'cards' &&
        (filterColumn ||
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
          filterColumn ||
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
          <PageSizeSelect
            :model-value="pagination.pageSize"
            label="baris"
            @update:model-value="setPageSize"
          />
        </div>
        <div
          v-if="$slots['mobile-filter']"
          class="shrink-0"
        >
          <slot name="mobile-filter" />
        </div>
        <div
          v-if="
            filterColumn || $slots['header-right'] || $slots['mobile-toolbar']
          "
          class="min-w-0 flex-1"
        >
          <slot name="mobile-toolbar">
            <slot name="header-right">
              <SearchInput
                v-model="search"
                :label="filterPlaceholder"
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
      class="border rounded-md bg-card overflow-x-auto"
      :class="mobile === 'cards' && 'hidden md:block'"
    >
      <DataTableGrid
        :state="state"
        :sort="sort"
        :column-count="columns.length"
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
