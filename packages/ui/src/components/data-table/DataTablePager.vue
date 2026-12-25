<script setup lang="ts" generic="TData extends RowData">
import type { RowData } from '@tanstack/vue-table'
import {
  ChevronLeft,
  ChevronRight,
  ChevronsLeft,
  ChevronsRight,
} from '@lucide/vue'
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
import PageSizeSelect from './PageSizeSelect.vue'
import type { useDataTable } from './useDataTable'

defineProps<{
  state: ReturnType<typeof useDataTable<TData>>
  hidePerPage?: boolean
}>()

const BUTTON = 'size-[var(--control-h-md,2rem)] p-0 sm:px-0'
const ICON = 'size-[var(--icon-control,0.875rem)]'
</script>

<template>
  <div class="grid-cols-1 items-center gap-3 px-2 lg:grid-cols-[1fr_auto_1fr]">
    <div
      v-if="!hidePerPage"
      class="flex items-center justify-center gap-2 shrink-0 lg:col-start-1 lg:row-start-1 lg:justify-start"
    >
      <PageSizeSelect
        :model-value="state.pagination.value.pageSize"
        label="baris per halaman"
        side="top"
        @update:model-value="state.setPageSize"
      />
    </div>
    <div
      class="text-center lg:col-start-3 lg:row-start-1 lg:text-right text-control text-muted-foreground"
    >
      Menampilkan {{ state.countText.value }}
    </div>
    <div
      class="order-first flex justify-center lg:order-none lg:col-start-2 lg:row-start-1"
    >
      <Pagination
        v-if="state.table.getPageCount() > 1"
        :page="state.pagination.value.pageIndex + 1"
        :items-per-page="state.pagination.value.pageSize"
        :total="state.total.value"
        :sibling-count="1"
        :show-edges="false"
        class="mx-0 w-auto"
        @update:page="state.setPage"
      >
        <PaginationContent
          v-slot="{ items }"
          class="flex items-center gap-1"
        >
          <PaginationFirst
            size="icon"
            :class="BUTTON"
          >
            <ChevronsLeft :class="ICON" />
          </PaginationFirst>
          <PaginationPrevious
            size="icon"
            :class="BUTTON"
          >
            <ChevronLeft :class="ICON" />
          </PaginationPrevious>

          <template
            v-for="(item, index) in items"
            :key="index"
          >
            <PaginationItem
              v-if="item.type === 'page'"
              :value="item.value"
              :is-active="item.value === state.pagination.value.pageIndex + 1"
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
            :class="BUTTON"
          >
            <ChevronRight :class="ICON" />
          </PaginationNext>
          <PaginationLast
            size="icon"
            :class="BUTTON"
          >
            <ChevronsRight :class="ICON" />
          </PaginationLast>
        </PaginationContent>
      </Pagination>
    </div>
  </div>
</template>
