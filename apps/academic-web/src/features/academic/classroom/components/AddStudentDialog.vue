<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { AlertCircle } from '@lucide/vue'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import { Input } from '@mts241alikhlash/ui/input'
import type { StudentRosterItem } from '@/features/academic/shared/roster/rosterApi'
import AddStudentPickerTable from './AddStudentPickerTable.vue'

const props = defineProps<{
  open: boolean
  className: string
  students: StudentRosterItem[]
  canReadStudents: boolean
  loading: boolean
  enrolling: boolean
  remainingCapacity: number
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  enroll: [studentIds: string[]]
}>()

const selectedIds = ref<Record<string, boolean>>({})
const searchQuery = ref('')

watch(
  () => props.open,
  (isOpen) => {
    if (!isOpen) return
    selectedIds.value = {}
    searchQuery.value = ''
  },
)

const filteredStudents = computed(() => {
  const query = searchQuery.value.trim().toLowerCase()
  if (!query) return props.students
  return props.students.filter(
    (s) =>
      (s.user.profile?.name?.toLowerCase().includes(query) ?? false) ||
      s.nis.includes(query) ||
      s.nisn.includes(query),
  )
})

const selectedList = computed(() =>
  Object.entries(selectedIds.value)
    .filter(([, selected]) => selected)
    .map(([id]) => id),
)

const headerCheckbox = computed<boolean | 'indeterminate'>(() => {
  const rows = filteredStudents.value
  if (rows.length === 0) return false
  const checked = rows.filter((s) => selectedIds.value[s.id]).length
  if (checked === rows.length) return true
  return checked > 0 ? 'indeterminate' : false
})

const submitLabel = computed(() => {
  if (props.enrolling) return 'Mendaftarkan...'
  return selectedList.value.length > 0
    ? `Daftarkan ${selectedList.value.length} Siswa`
    : 'Pilih siswa dulu'
})

function toggleStudent(id: string, checked: boolean) {
  if (checked && selectedList.value.length >= props.remainingCapacity) return
  selectedIds.value = { ...selectedIds.value, [id]: checked }
}

function toggleAll(checked: boolean) {
  const next = { ...selectedIds.value }
  let count = 0
  for (const s of filteredStudents.value) {
    if (checked && count >= props.remainingCapacity) break
    next[s.id] = checked
    if (checked) count += 1
  }
  selectedIds.value = next
}
</script>

<template>
  <Dialog
    :open="open"
    :busy="enrolling"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="xl">
      <DialogHeader standard>
        <DialogTitle>Tambah Siswa ke {{ className }}</DialogTitle>
        <DialogDescription>
          Pilih siswa yang akan didaftarkan ke kelas ini.
        </DialogDescription>
      </DialogHeader>

      <DialogBody class="flex min-h-0 flex-1 flex-col gap-3">
        <Alert
          v-if="!canReadStudents"
          role="status"
        >
          <AlertCircle class="size-4" />
          <AlertDescription>
            Daftar siswa tidak dapat dimuat karena akun Anda tidak memiliki izin
            membaca data siswa.
          </AlertDescription>
        </Alert>

        <template v-else>
          <div
            class="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between"
          >
            <div class="flex flex-wrap items-center gap-x-3 gap-y-1 text-sm">
              <span class="text-muted-foreground">
                {{ filteredStudents.length }} siswa tersedia
              </span>
              <span
                v-if="remainingCapacity <= 0"
                class="font-medium text-destructive"
              >
                Kelas sudah penuh
              </span>
              <span
                v-else
                class="text-muted-foreground"
              >
                Sisa kapasitas: {{ remainingCapacity - selectedList.length }}
              </span>
            </div>
            <Input
              v-model="searchQuery"
              placeholder="Cari nama / NIS / NISN..."
              class="w-full sm:max-w-xs"
            />
          </div>

          <AddStudentPickerTable
            :students="filteredStudents"
            :selected-ids="selectedIds"
            :header-checkbox="headerCheckbox"
            :loading="loading"
            @toggle-all="toggleAll"
            @toggle-one="toggleStudent"
          />
        </template>
      </DialogBody>

      <DialogFooter
        standard
        class="justify-between"
      >
        <Button
          type="button"
          variant="outline"
          :disabled="enrolling"
          @click="emit('update:open', false)"
        >
          Batal
        </Button>
        <Button
          type="button"
          :disabled="selectedList.length === 0 || enrolling || !canReadStudents"
          @click="emit('enroll', selectedList)"
        >
          {{ submitLabel }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
