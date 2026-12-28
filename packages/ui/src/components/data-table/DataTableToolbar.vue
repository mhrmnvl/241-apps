<script setup lang="ts" generic="TData extends RowData">
import { computed, ref } from 'vue'
import type { RowData } from '@tanstack/vue-table'
import FilterButton from '../FilterButton.vue'
import FilterDialog from '../FilterDialog.vue'
import SearchInput from '../SearchInput.vue'
import ColumnMenu from './ColumnMenu.vue'
import FilterChips from './FilterChips.vue'
import PageSizeSelect from './PageSizeSelect.vue'
import type { DataTableProps } from './types'
import type { useDataTable } from './useDataTable'

const props = defineProps<
  Pick<
    DataTableProps<TData>,
    | 'activeFilters'
    | 'filterColumn'
    | 'filterPlaceholder'
    | 'hidePerPage'
    | 'itemLabel'
    | 'mobile'
  > & { state: ReturnType<typeof useDataTable<TData>> }
>()

defineSlots<{
  search?: () => unknown
  filters?: () => unknown
  'mobile-filter'?: () => unknown
  'mobile-chips'?: () => unknown
  actions?: () => unknown
}>()

const filterOpen = ref(false)

const search = computed({
  get: () => {
    const text = props.state.columnFilters.value.find(
      ({ id }) => id === props.filterColumn,
    )?.value
    return typeof text === 'string' ? text : ''
  },
  set: (text) => {
    if (props.filterColumn)
      props.state.table.getColumn(props.filterColumn)?.setFilterValue(text)
  },
})

function resetFilters() {
  props.activeFilters?.forEach((filter) => filter.clear())
}
</script>

<template>
  <div
    v-if="
      filterColumn ||
      $slots.search ||
      $slots.filters ||
      $slots.actions ||
      state.columnChoice.isAvailable.value
    "
    data-slot="table-toolbar"
    :class="[
      'flex-col gap-2 sm:flex-row sm:flex-wrap sm:items-end',
      mobile === 'cards' ? 'hidden md:flex' : 'flex',
    ]"
  >
    <div
      data-slot="table-bar"
      :class="[
        'flex flex-col gap-2 sm:min-w-fit sm:flex-1 sm:flex-row sm:flex-wrap sm:items-end sm:gap-0',
        'sm:[&>*:not(:first-child)]:-ml-px sm:[&>*:not(:first-child)_:is(button:not([role=checkbox],[role=switch]),input)]:rounded-l-none sm:[&>*:not(:last-child)_:is(button:not([role=checkbox],[role=switch]),input)]:rounded-r-none sm:[&>*:focus-within]:z-10',
        'sm:[&_[data-slot=button]]:border-input sm:[&>[data-slot=search-input]]:min-w-48 sm:[&>[data-slot=search-input]]:flex-1',
      ]"
    >
      <div v-if="state.columnChoice.isAvailable.value">
        <ColumnMenu :state="state" />
      </div>
      <slot name="search">
        <SearchInput
          v-if="filterColumn"
          v-model="search"
          :label="filterPlaceholder"
        />
      </slot>
      <div v-if="activeFilters">
        <FilterButton
          :count="activeFilters.length"
          @click="filterOpen = true"
        />
      </div>
      <slot
        v-else
        name="filters"
      />
    </div>
    <div
      v-if="$slots.actions"
      class="flex items-center gap-2"
    >
      <slot name="actions" />
    </div>
    <FilterChips
      v-if="activeFilters"
      class="sm:w-full"
      :filters="activeFilters"
    />
  </div>

  <div
    v-if="
      mobile === 'cards' &&
      (filterColumn ||
        $slots.search ||
        $slots.filters ||
        $slots['mobile-filter'] ||
        $slots.actions)
    "
    data-slot="table-toolbar-phone"
    class="flex flex-col gap-2 md:hidden"
  >
    <div
      v-if="$slots.filters && !activeFilters && !$slots['mobile-filter']"
      class="flex flex-wrap items-end gap-2 [&>*]:grow"
    >
      <slot name="filters" />
    </div>
    <div
      v-if="
        filterColumn ||
        $slots.search ||
        activeFilters ||
        $slots['mobile-filter'] ||
        (!hidePerPage && state.pagerVisible.value)
      "
      class="flex items-center gap-2"
    >
      <div
        v-if="!hidePerPage && state.pagerVisible.value"
        class="flex shrink-0 items-center gap-1.5"
      >
        <PageSizeSelect
          :model-value="state.pagination.value.pageSize"
          label="baris"
          @update:model-value="state.setPageSize"
        />
      </div>
      <FilterButton
        v-if="activeFilters"
        :count="activeFilters.length"
        @click="filterOpen = true"
      />
      <slot
        v-else
        name="mobile-filter"
      />
      <div
        v-if="filterColumn || $slots.search"
        class="flex min-w-0 flex-1 items-center gap-2 [&>*:first-child]:flex-1"
      >
        <slot name="search">
          <SearchInput
            v-model="search"
            :label="filterPlaceholder"
          />
        </slot>
      </div>
    </div>
    <FilterChips
      v-if="activeFilters"
      :filters="activeFilters"
    />
    <slot
      v-else
      name="mobile-chips"
    />
    <div
      v-if="$slots.actions"
      class="flex flex-wrap items-center gap-2"
    >
      <slot name="actions" />
    </div>
  </div>

  <FilterDialog
    v-if="activeFilters"
    v-model:open="filterOpen"
    title="Filter"
    :description="`Pilih ${itemLabel ?? 'data'} yang ditampilkan.`"
    @reset="resetFilters"
  >
    <slot name="filters" />
  </FilterDialog>
</template>
