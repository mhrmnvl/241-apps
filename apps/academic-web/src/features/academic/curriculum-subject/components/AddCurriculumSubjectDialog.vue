<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { AlertCircle, Loader2 } from '@lucide/vue'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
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
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from '@mts241alikhlash/ui/table'
import type { SubjectOption } from '../types'

const props = defineProps<{
  open: boolean
  subjects: SubjectOption[]
  existingSubjectIds: string[]
  canReadSubjects: boolean
  loadingSubjects: boolean
  passingScore?: number
  saving: boolean
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  save: [subjectIds: string[]]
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

const filteredSubjects = computed(() => {
  const existing = new Set(props.existingSubjectIds)
  const query = searchQuery.value.trim().toLowerCase()
  return props.subjects.filter(
    (s) =>
      !existing.has(s.id) &&
      (!query ||
        s.name.toLowerCase().includes(query) ||
        Boolean(s.code?.toLowerCase().includes(query))),
  )
})

const selectedList = computed(() =>
  Object.entries(selectedIds.value)
    .filter(([, selected]) => selected)
    .map(([id]) => id),
)

const headerCheckbox = computed<boolean | 'indeterminate'>(() => {
  const rows = filteredSubjects.value
  if (rows.length === 0) return false
  const checkedCount = rows.filter((s) => selectedIds.value[s.id]).length
  if (checkedCount === rows.length) return true
  return checkedCount > 0 ? 'indeterminate' : false
})

const defaultsText = computed(
  () =>
    `Masuk dengan 2 jam per minggu${props.passingScore === undefined ? '' : ` dan KKM ${props.passingScore}`}. Ubah langsung di tabel.`,
)

const saveLabel = computed(() => {
  if (props.saving) return 'Menyimpan...'
  return selectedList.value.length > 0
    ? `Tambahkan ${selectedList.value.length} Mata Pelajaran`
    : 'Pilih mata pelajaran dulu'
})

function toggleSubject(id: string, checked: boolean) {
  selectedIds.value = { ...selectedIds.value, [id]: checked }
}

function toggleAll(checked: boolean) {
  const next = { ...selectedIds.value }
  for (const subject of filteredSubjects.value) next[subject.id] = checked
  selectedIds.value = next
}
</script>

<template>
  <Dialog
    :open="open"
    :busy="saving"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="xl">
      <DialogHeader standard>
        <DialogTitle>Tambah Mata Pelajaran ke Kurikulum</DialogTitle>
        <DialogDescription>{{ defaultsText }}</DialogDescription>
      </DialogHeader>

      <DialogBody class="flex min-h-0 flex-1 flex-col gap-3">
        <Alert
          v-if="!canReadSubjects"
          role="status"
        >
          <AlertCircle class="size-4" />
          <AlertDescription>
            Daftar mata pelajaran tidak dapat dimuat karena akun Anda tidak
            memiliki izin membaca data mata pelajaran.
          </AlertDescription>
        </Alert>

        <template v-else>
          <div
            class="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between"
          >
            <p class="shrink-0 text-sm text-muted-foreground">
              {{
                loadingSubjects
                  ? 'Memuat mata pelajaran...'
                  : `${filteredSubjects.length} mata pelajaran tersedia`
              }}
            </p>
            <Input
              v-model="searchQuery"
              placeholder="Cari nama / kode mata pelajaran..."
              class="w-full sm:max-w-xs"
            />
          </div>

          <div class="min-h-0 flex-1 overflow-y-auto rounded-md border">
            <Table>
              <TableHeader>
                <TableRow>
                  <TableHead class="w-[50px] px-4 text-center">
                    <Checkbox
                      :model-value="headerCheckbox"
                      aria-label="Pilih semua"
                      @update:model-value="(val) => toggleAll(val === true)"
                    />
                  </TableHead>
                  <TableHead class="w-[50px] px-4 text-center">No</TableHead>
                  <TableHead class="px-4">Kode</TableHead>
                  <TableHead class="px-4">Nama Mata Pelajaran</TableHead>
                </TableRow>
              </TableHeader>
              <TableBody>
                <TableRow v-if="loadingSubjects">
                  <TableCell
                    :colspan="4"
                    class="h-24 text-center text-muted-foreground"
                  >
                    <Loader2 class="mx-auto size-5 animate-spin" />
                  </TableCell>
                </TableRow>
                <TableRow
                  v-for="(subject, idx) in filteredSubjects"
                  v-else-if="filteredSubjects.length > 0"
                  :key="subject.id"
                  class="cursor-pointer"
                  :class="{ 'bg-primary/5': selectedIds[subject.id] }"
                  @click="toggleSubject(subject.id, !selectedIds[subject.id])"
                >
                  <TableCell
                    class="w-[50px] px-4 text-center"
                    @click.stop
                  >
                    <Checkbox
                      :model-value="Boolean(selectedIds[subject.id])"
                      aria-label="Pilih baris"
                      @update:model-value="
                        (val) => toggleSubject(subject.id, val === true)
                      "
                    />
                  </TableCell>
                  <TableCell class="w-[50px] px-4 text-center">{{
                    idx + 1
                  }}</TableCell>
                  <TableCell class="px-4">{{ subject.code || '-' }}</TableCell>
                  <TableCell class="px-4">{{ subject.name }}</TableCell>
                </TableRow>
                <TableRow v-else>
                  <TableCell
                    :colspan="4"
                    class="h-24 text-center text-muted-foreground"
                  >
                    Tidak ada mata pelajaran tersedia untuk ditambahkan.
                  </TableCell>
                </TableRow>
              </TableBody>
            </Table>
          </div>
        </template>
      </DialogBody>

      <DialogFooter
        standard
        class="justify-between"
      >
        <Button
          type="button"
          variant="outline"
          :disabled="saving"
          @click="emit('update:open', false)"
        >
          Batal
        </Button>
        <Button
          type="button"
          :disabled="selectedList.length === 0 || saving || !canReadSubjects"
          @click="emit('save', selectedList)"
        >
          <Loader2
            v-if="saving"
            class="size-4 animate-spin"
          />
          {{ saveLabel }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
