<script setup lang="ts">
import type { DeleteActionCallbacks } from '@mts241alikhlash/ui'
import { computed, ref, watch } from 'vue'
import { Eye, EyeOff, Trash2 } from '@lucide/vue'
import { ConfirmDialog, DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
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

const selectedIds = ref<Set<string>>(new Set())
const isBulkAlertOpen = ref(false)
const isShowAlertOpen = ref(false)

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
  isShowAlertOpen.value = false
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
          <template v-if="canUpdate">
            <Button
              type="button"
              variant="outline"
              size="sm"
              :disabled="isMarking"
              @click="isShowAlertOpen = true"
            >
              <Eye class="size-4" />
              Tampilkan di Situs
            </Button>
            <Button
              type="button"
              variant="outline"
              size="sm"
              :disabled="isMarking"
              @click="markSelected(false)"
            >
              <EyeOff class="size-4" />
              Sembunyikan dari Situs
            </Button>
          </template>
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
      v-model:open="isShowAlertOpen"
      title="Tampilkan agenda terpilih di situs?"
      :description="`Nama, kategori, tanggal, dan jam ${selectedCount} agenda ini akan dapat dibaca semua orang di internet.`"
      :confirm-label="isMarking ? 'Menyimpan...' : 'Tampilkan'"
      :busy="isMarking"
      @confirm="markSelected(true)"
    />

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
