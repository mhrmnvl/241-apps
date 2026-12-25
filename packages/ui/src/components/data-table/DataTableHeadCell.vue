<script setup lang="ts" generic="TData extends RowData">
import { computed } from 'vue'
import { FlexRender } from '@tanstack/vue-table'
import type { Header, RowData } from '@tanstack/vue-table'
import { ChevronDown, ChevronsUpDown, ChevronUp } from '@lucide/vue'
import { TableHead } from '@mts241alikhlash/ui/table'
import type { DataTableFeatures } from '../dataTableFeatures'
import { alignClass, columnClass, columnStyle } from './columnLayout'
import type { useColumnSort } from './useColumnSort'

const props = defineProps<{
  header: Header<DataTableFeatures, TData, unknown>
  sort: ReturnType<typeof useColumnSort<TData>>
  hasFixedPins: boolean
}>()

const column = computed(() => props.header.column)
const state = computed(() => props.sort.sortState(column.value))
const isSortable = computed(
  () => !props.header.isPlaceholder && props.sort.canSort(column.value),
)
</script>

<template>
  <TableHead
    class="px-4"
    :style="columnStyle(column, hasFixedPins)"
    :aria-sort="sort.ariaSort(column)"
    :class="columnClass(column, 'header')"
  >
    <button
      v-if="isSortable"
      type="button"
      class="group -mx-1.5 flex w-[calc(100%+0.75rem)] items-center gap-2 px-1.5 py-0.5 font-inherit rounded-sm outline-none hover:text-foreground focus-visible:bg-foreground/10 focus-visible:text-foreground"
      @click="sort.toggleSort(column, $event)"
    >
      <span
        class="min-w-0 flex-1"
        :class="alignClass(column) ?? 'text-left'"
      >
        <FlexRender
          :render="column.columnDef.header"
          :props="header.getContext()"
        />
      </span>
      <ChevronUp
        v-if="state === 'asc'"
        class="size-3 shrink-0"
      />
      <ChevronDown
        v-else-if="state === 'desc'"
        class="size-3 shrink-0"
      />
      <ChevronsUpDown
        v-else
        class="size-3 shrink-0 opacity-40"
      />
    </button>
    <FlexRender
      v-else-if="!header.isPlaceholder"
      :render="column.columnDef.header"
      :props="header.getContext()"
    />
  </TableHead>
</template>
