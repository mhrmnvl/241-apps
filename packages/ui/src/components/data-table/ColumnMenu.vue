<script setup lang="ts" generic="TData extends RowData">
import { computed } from 'vue'
import type { RowData } from '@tanstack/vue-table'
import { Columns3 } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import {
  DropdownMenu,
  DropdownMenuCheckboxItem,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from '@mts241alikhlash/ui/dropdown-menu'
import { choosableColumns, columnLabel } from './columnChoice'
import type { useDataTable } from './useDataTable'

const props = defineProps<{
  state: ReturnType<typeof useDataTable<TData>>
}>()

const columns = computed(() => props.state.table.getAllLeafColumns())
const shownCount = computed(
  () => props.state.table.getVisibleLeafColumns().length,
)
const hasHidden = computed(() => shownCount.value < columns.value.length)
</script>

<template>
  <DropdownMenu>
    <DropdownMenuTrigger as-child>
      <Button
        type="button"
        variant="outline"
      >
        <Columns3 aria-hidden="true" />
        Kolom
        <span
          v-if="hasHidden"
          class="text-muted-foreground"
        >
          {{ shownCount }}/{{ columns.length }}
        </span>
      </Button>
    </DropdownMenuTrigger>
    <DropdownMenuContent align="start">
      <DropdownMenuLabel
        class="rounded-sm bg-secondary text-secondary-foreground"
      >
        {{ shownCount }} dari {{ columns.length }} tampil
      </DropdownMenuLabel>
      <DropdownMenuCheckboxItem
        v-for="column in choosableColumns(columns)"
        :key="column.id"
        :model-value="column.getIsVisible()"
        class="justify-between gap-6 pl-2 [&>span:first-child]:hidden"
        @update:model-value="column.toggleVisibility($event === true)"
        @select.prevent
      >
        {{ columnLabel(column) }}
        <i
          aria-hidden="true"
          :class="[
            'flex h-4 w-7 rounded-full p-0.5 after:size-3 after:rounded-full after:bg-card',
            column.getIsVisible() ? 'justify-end bg-primary' : 'bg-input',
          ]"
        />
      </DropdownMenuCheckboxItem>
      <DropdownMenuSeparator />
      <DropdownMenuItem
        :disabled="!hasHidden"
        @select="state.columnChoice.reset"
      >
        Atur Ulang
      </DropdownMenuItem>
    </DropdownMenuContent>
  </DropdownMenu>
</template>
