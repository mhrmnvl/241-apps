<script setup lang="ts">
import type { DeleteActionCallbacks } from '@mts241alikhlash/ui'
import { computed, ref } from 'vue'
import { Trash2 } from '@lucide/vue'
import { ConfirmDialog, DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import PublicMarkActions from '@/features/academic/shared/PublicMarkActions.vue'
import { useSelectedRows } from '@/features/academic/shared/useSelectedRows'
import type { CalendarEventData } from '../types'
import { createCalendarColumns } from './calendarColumns'

const props = withDefaults(
  defineProps<{
    tableEvents: CalendarEventData[]
    isLoading?: boolean
    isDeletingBulk?: boolean
    isMarking?: boolean
    canUpdate?: boolean
    canDelete?: boolean
  }>(),
  {
    isLoading: false,
    isDeletingBulk: false,
    isMarking: false,
    canUpdate: false,
    canDelete: false,
  },
)

const emit = defineEmits<{
  'delete-bulk': [ids: string[]]
  'set-public': [ids: string[], isPublic: boolean]
  'delete-one': [eventObj: CalendarEventData, callbacks: DeleteActionCallbacks]
  edit: [eventObj: CalendarEventData]
}>()

const isBulkAlertOpen = ref(false)
const {
  selectedIds,
  selectedCount,
  selection,
  clearSelection: clearRows,
} = useSelectedRows(() => props.tableEvents, 'agenda kalender')

function clearSelection() {
  clearRows()
  isBulkAlertOpen.value = false
}

defineExpose({ clearSelection })

const columns = computed(() =>
  createCalendarColumns({
    actions: {
      showActions: props.canUpdate || props.canDelete,
      canUpdate: props.canUpdate,
      canDelete: props.canDelete,
      onEdit: (item) => emit('edit', item),
      onDelete: (item, callbacks) => emit('delete-one', item, callbacks),
    },
    selection,
  }),
)

function markSelected(isPublic: boolean) {
  emit('set-public', [...selectedIds.value], isPublic)
}

function confirmBulkDelete() {
  const ids = [...selectedIds.value]
  if (ids.length === 0) return
  emit('delete-bulk', ids)
}
</script>

<template>
  <div class="space-y-4">
    <DataTable
      mobile="cards"
      :columns="columns"
      :data="tableEvents"
      :is-loading="isLoading"
      item-label="agenda kalender"
      filter-column="title"
      filter-placeholder="Cari nama agenda..."
    >
      <template
        v-if="$slots.filters"
        #filters
      >
        <slot name="filters" />
      </template>
      <template
        v-if="selectedCount > 0"
        #actions
      >
        <div class="flex flex-wrap items-center gap-2">
          <span class="text-sm text-muted-foreground">
            {{ selectedCount }} baris dipilih
          </span>
          <PublicMarkActions
            v-if="canUpdate"
            :is-marking="isMarking"
            title="Tampilkan agenda terpilih di situs?"
            :description="`Nama, kategori, tanggal, dan jam ${selectedCount} agenda ini akan dapat dibaca semua orang di internet.`"
            @set-public="markSelected"
          />
          <Button
            v-if="canDelete"
            type="button"
            variant="destructive"
            size="sm"
            :disabled="isDeletingBulk"
            data-testid="bulk-delete-trigger"
            @click="isBulkAlertOpen = true"
          >
            <Trash2 class="size-4" />
            {{ isDeletingBulk ? 'Menghapus...' : 'Hapus Terpilih' }}
          </Button>
        </div>
      </template>

      <template #empty>
        <DataTableEmpty message="Belum ada agenda kalender terdaftar." />
      </template>
    </DataTable>

    <ConfirmDialog
      v-model:open="isBulkAlertOpen"
      title="Hapus agenda terpilih?"
      :description="`Tindakan ini tidak dapat dibatalkan. ${selectedCount} agenda kalender yang dipilih akan dihapus secara permanen.`"
      :confirm-label="isDeletingBulk ? 'Menghapus...' : 'Hapus'"
      :busy="isDeletingBulk"
      destructive
      data-testid="bulk-delete-confirm"
      @confirm="confirmBulkDelete"
    />
  </div>
</template>
