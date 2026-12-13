<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { Trash2 } from '@lucide/vue'
import { DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
import {
  AlertDialog,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from '@mts241alikhlash/ui/alert-dialog'
import { Button } from '@mts241alikhlash/ui/button'
import type { DeleteActionCallbacks } from '@/shared/table'
import type { CalendarEventData } from '../types'
import { createCalendarColumns } from './calendarColumns'

const props = withDefaults(
  defineProps<{
    tableEvents: CalendarEventData[]
    isLoading?: boolean
    isDeletingBulk?: boolean
    canUpdate?: boolean
    canDelete?: boolean
  }>(),
  {
    isLoading: false,
    isDeletingBulk: false,
    canUpdate: false,
    canDelete: false,
  },
)

const emit = defineEmits<{
  'delete-bulk': [ids: string[]]
  'delete-one': [eventObj: CalendarEventData, callbacks: DeleteActionCallbacks]
  edit: [eventObj: CalendarEventData]
}>()

const selectedIds = ref<Set<string>>(new Set())
const isBulkAlertOpen = ref(false)

watch(
  () => props.tableEvents,
  (rows) => {
    const validIds = new Set(rows.map((row) => row.id))
    const pruned = new Set(
      [...selectedIds.value].filter((id) => validIds.has(id)),
    )
    if (pruned.size !== selectedIds.value.size) {
      selectedIds.value = pruned
    }
  },
)

function clearSelection() {
  selectedIds.value = new Set()
  isBulkAlertOpen.value = false
}

defineExpose({ clearSelection })

const selectedCount = computed(() => selectedIds.value.size)

function toggleOne(row: CalendarEventData, checked: boolean) {
  const next = new Set(selectedIds.value)
  if (checked) next.add(row.id)
  else next.delete(row.id)
  selectedIds.value = next
}

function toggleAllVisible(checked: boolean) {
  selectedIds.value = checked
    ? new Set(props.tableEvents.map((row) => row.id))
    : new Set()
}

const columns = computed(() =>
  createCalendarColumns({
    actions: {
      showActions: props.canUpdate || props.canDelete,
      canUpdate: props.canUpdate,
      canDelete: props.canDelete,
      onEdit: (item) => emit('edit', item),
      onDelete: (item, callbacks) => emit('delete-one', item, callbacks),
    },
    selection: {
      rows: () => props.tableEvents,
      isSelected: (id) => selectedIds.value.has(id),
      toggleOne,
      toggleAllVisible,
      ariaLabelAll: 'Pilih semua agenda kalender',
      ariaLabelRow: 'Pilih agenda kalender',
    },
  }),
)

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
        v-if="canDelete && selectedCount > 0"
        #header-left
      >
        <div class="flex items-center gap-2">
          <span class="text-sm text-muted-foreground">
            {{ selectedCount }} baris dipilih
          </span>
          <Button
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

    <AlertDialog v-model:open="isBulkAlertOpen">
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>Hapus agenda terpilih?</AlertDialogTitle>
          <AlertDialogDescription>
            Tindakan ini tidak dapat dibatalkan. {{ selectedCount }} agenda
            kalender yang dipilih akan dihapus secara permanen.
          </AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <Button
            type="button"
            variant="outline"
            :disabled="isDeletingBulk"
            @click="isBulkAlertOpen = false"
          >
            Batal
          </Button>
          <Button
            type="button"
            variant="destructive"
            :disabled="isDeletingBulk"
            data-testid="bulk-delete-confirm"
            @click="confirmBulkDelete"
          >
            {{ isDeletingBulk ? 'Menghapus...' : 'Hapus' }}
          </Button>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  </div>
</template>
