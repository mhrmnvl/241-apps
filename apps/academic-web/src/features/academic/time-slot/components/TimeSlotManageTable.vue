<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { Loader2 } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from '@mts241alikhlash/ui/alert-dialog'
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from '@mts241alikhlash/ui/table'
import { useTimeSlotManager } from '../composables/useTimeSlotManager'
import type { EditableTimeSlotRow } from '../composables/useTimeSlotManager'
import TimeSlotRow from './TimeSlotRow.vue'

const props = defineProps<{
  canEdit: boolean
  canDelete: boolean
}>()

const { can } = useRoleGuard()
const {
  rows,
  types,
  loading,
  hasChanges,
  load,
  addRow,
  applyType,
  applyStart,
  gapBefore,
  saveAll,
  deleteRow,
} = useTimeSlotManager()

const pendingDeleteIndex = ref<number | null>(null)

onMounted(() => {
  if (can('time-slots.read')) void load()
})

async function confirmDelete() {
  const index = pendingDeleteIndex.value
  pendingDeleteIndex.value = null
  if (index === null) return
  const row = rows.value[index]
  if (row) await deleteRow(row, index)
}

function requestDelete(row: EditableTimeSlotRow, index: number) {
  if (row.id === null) {
    void deleteRow(row, index)
    return
  }
  pendingDeleteIndex.value = index
}

function gapLabel(index: number): string | null {
  const gap = gapBefore(index)
  if (gap === null) return null
  return gap > 0
    ? `Ada jeda ${gap} menit dari jam sebelumnya`
    : `Bertabrakan ${Math.abs(gap)} menit dengan jam sebelumnya`
}

defineExpose({ addRow, saveAll, hasChanges, loading })
</script>

<template>
  <div class="overflow-hidden rounded-md border bg-background">
    <div class="overflow-x-auto">
      <Table>
        <TableHeader>
          <TableRow>
            <TableHead class="w-20 text-center font-medium">Urutan</TableHead>
            <TableHead class="min-w-[160px] text-center font-medium">
              Nama Jam
            </TableHead>
            <TableHead class="w-32 text-center font-medium">Mulai</TableHead>
            <TableHead class="w-32 text-center font-medium">Selesai</TableHead>
            <TableHead class="w-24 text-center font-medium">Durasi</TableHead>
            <TableHead class="min-w-[150px] text-center font-medium">
              Tipe
            </TableHead>
            <TableHead
              v-if="props.canEdit || props.canDelete"
              class="w-20 text-center font-medium"
            >
              Aksi
            </TableHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          <TableRow v-if="loading">
            <TableCell
              :colspan="props.canEdit || props.canDelete ? 7 : 6"
              class="h-32 text-center text-muted-foreground"
            >
              <Loader2 class="mx-auto size-6 animate-spin" />
            </TableCell>
          </TableRow>

          <TableRow v-else-if="rows.length === 0">
            <TableCell
              :colspan="props.canEdit || props.canDelete ? 7 : 6"
              class="h-32 text-center text-sm text-muted-foreground italic"
            >
              Belum ada jam pelajaran. Klik "Tambah Baris" untuk membuat.
            </TableCell>
          </TableRow>

          <TimeSlotRow
            v-for="(row, index) in rows"
            v-else
            :key="row.id ?? `draft-${index}`"
            :row="row"
            :types="types"
            :gap-label="gapLabel(index)"
            :can-edit="props.canEdit"
            :can-delete="props.canDelete"
            @update-order="(val) => (row.order = val)"
            @update-name="(val) => (row.name = val)"
            @change-start="(val) => applyStart(row, val)"
            @update-end="(val) => (row.endTime = val)"
            @change-type="(typeId) => applyType(row, typeId)"
            @request-delete="requestDelete(row, index)"
          />
        </TableBody>
      </Table>
    </div>
  </div>

  <AlertDialog
    :open="pendingDeleteIndex !== null"
    @update:open="(value) => !value && (pendingDeleteIndex = null)"
  >
    <AlertDialogContent>
      <AlertDialogHeader>
        <AlertDialogTitle>Hapus Jam Pelajaran?</AlertDialogTitle>
        <AlertDialogDescription>
          Data jam pelajaran yang dihapus tidak dapat dikembalikan.
        </AlertDialogDescription>
      </AlertDialogHeader>
      <AlertDialogFooter>
        <AlertDialogCancel @click="pendingDeleteIndex = null">
          Batal
        </AlertDialogCancel>
        <AlertDialogAction
          class="bg-destructive text-destructive-foreground hover:bg-destructive/90"
          @click="void confirmDelete()"
        >
          Hapus
        </AlertDialogAction>
      </AlertDialogFooter>
    </AlertDialogContent>
  </AlertDialog>
</template>
