<script setup lang="ts" generic="TData extends RowData">
import { computed } from 'vue'
import type { RowData } from '@tanstack/vue-table'
import { ChevronLeft, ChevronRight } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import { rowClass } from './columnLayout'
import DataTableCard from './DataTableCard.vue'
import type { useDataTable } from './useDataTable'

const props = defineProps<{
  state: ReturnType<typeof useDataTable<TData>>
  isLoading?: boolean
  isRowClickable: (row: TData) => boolean
}>()

const emit = defineEmits<{ rowClick: [row: TData, event: MouseEvent] }>()

const pageNumber = computed(() => props.state.pagination.value.pageIndex + 1)
const pageTotal = computed(() => Math.max(props.state.table.getPageCount(), 1))
</script>

<template>
  <div data-slot="data-table-cards">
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
      v-else-if="state.table.getRowModel().rows.length"
      class="divide-y rounded-md border bg-card"
    >
      <li
        v-for="(row, index) in state.table.getRowModel().rows"
        :key="row.id"
        class="flex min-w-0 items-start"
        :class="rowClass(index, isRowClickable(row.original))"
        @click="emit('rowClick', row.original, $event)"
      >
        <DataTableCard :row="row" />
      </li>
    </ul>
    <div
      v-else
      class="rounded-md border p-4 text-center text-control text-muted-foreground"
    >
      <slot name="empty">Tidak ada data.</slot>
    </div>
    <div
      v-if="state.pagerVisible.value"
      class="mt-2.5 flex items-center justify-between gap-2"
    >
      <p class="text-control text-muted-foreground">
        {{ state.countText.value }}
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
          @click="state.setPage(pageNumber - 1)"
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
          @click="state.setPage(pageNumber + 1)"
        >
          <ChevronRight />
        </Button>
      </div>
    </div>
  </div>
</template>
