<script setup lang="ts">
import { computed, reactive, ref, watch } from 'vue'
import { AlertCircle, Loader2 } from '@lucide/vue'
import { AppCombobox } from '@mts241alikhlash/ui'
import type { ComboboxOption } from '@mts241alikhlash/ui'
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
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { formatEntityName } from '@mts241alikhlash/web-shared/utils/utils'
import type { EmployeeRosterItem } from '@/features/academic/shared/roster/rosterApi'
import type {
  ClassroomEnrollment,
  ClassroomStructure,
  StructureFormValues,
} from '../types'

const props = defineProps<{
  open: boolean
  employees: EmployeeRosterItem[]
  canReadEmployees: boolean
  currentSupervisorLabel: string
  enrollments: ClassroomEnrollment[]
  classroomStructure: ClassroomStructure | null
  currentEmployeeId: string | null
  isSaving: boolean
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  save: [values: StructureFormValues]
}>()

const OFFICER_FIELDS = [
  { name: 'presidentId', label: 'Ketua Kelas' },
  { name: 'vicePresidentId', label: 'Wakil Ketua' },
  { name: 'secretaryId', label: 'Sekretaris' },
  { name: 'treasurerId', label: 'Bendahara' },
] as const

const form = reactive<StructureFormValues>({
  supervisorId: '',
  presidentId: '',
  vicePresidentId: '',
  secretaryId: '',
  treasurerId: '',
})
const validationError = ref<string | null>(null)

const employeeOptions = computed<ComboboxOption[]>(() =>
  props.employees.map((emp) => ({
    value: emp.id,
    label: formatEntityName(emp.user?.profile?.name ?? emp.nip ?? emp.id),
  })),
)

const studentOptions = computed<ComboboxOption[]>(() =>
  props.enrollments.map((enrollment) => {
    const name = enrollment.student?.user?.profile?.name ?? enrollment.studentId
    const nis = enrollment.student?.nis
    return {
      value: enrollment.studentId,
      label: nis
        ? `${formatEntityName(name)} (${nis})`
        : formatEntityName(name),
    }
  }),
)

watch(
  () => props.open,
  (isOpen) => {
    if (!isOpen) return
    validationError.value = null
    form.supervisorId = props.currentEmployeeId ?? ''
    form.presidentId = props.classroomStructure?.presidentId ?? ''
    form.vicePresidentId = props.classroomStructure?.vicePresidentId ?? ''
    form.secretaryId = props.classroomStructure?.secretaryId ?? ''
    form.treasurerId = props.classroomStructure?.treasurerId ?? ''
  },
  { immediate: true },
)

function handleSubmit() {
  validationError.value = null
  if (props.canReadEmployees && !form.supervisorId) {
    validationError.value = 'Wali kelas wajib dipilih.'
    return
  }
  emit('save', { ...form })
}
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Kelola Struktur Kelas</DialogTitle>
        <DialogDescription>
          Atur wali kelas dan pengurus kelas pada semester aktif.
        </DialogDescription>
      </DialogHeader>

      <form
        class="flex min-h-0 flex-1 flex-col"
        @submit.prevent="handleSubmit"
      >
        <DialogBody class="space-y-4">
          <Alert
            v-if="!canReadEmployees"
            role="status"
            data-testid="structure-employee-permission-notice"
          >
            <AlertCircle class="size-4" />
            <AlertDescription>
              Daftar pegawai tidak dapat dimuat karena akun Anda tidak memiliki
              izin membaca data pegawai. Wali kelas saat ini ({{
                currentSupervisorLabel || '-'
              }}) dipertahankan.
            </AlertDescription>
          </Alert>

          <FloatingLabelField
            v-if="canReadEmployees"
            label="Wali Kelas"
            required
            floating
          >
            <AppCombobox
              v-model="form.supervisorId"
              :options="employeeOptions"
              placeholder="Pilih wali kelas..."
              search-placeholder="Cari nama guru..."
              empty-text="Guru tidak ditemukan."
              :disabled="isSaving"
              :clearable="false"
            />
          </FloatingLabelField>

          <FloatingLabelField
            v-else
            label="Wali Kelas"
            floating
          >
            <Input
              :model-value="currentSupervisorLabel || '-'"
              disabled
            />
          </FloatingLabelField>

          <FloatingLabelField
            v-for="field in OFFICER_FIELDS"
            :key="field.name"
            :label="field.label"
            floating
          >
            <AppCombobox
              v-model="form[field.name]"
              :options="studentOptions"
              placeholder="Pilih siswa..."
              search-placeholder="Cari nama siswa..."
              empty-text="Siswa tidak ditemukan."
              :disabled="isSaving"
              clearable
            />
          </FloatingLabelField>

          <Alert
            v-if="validationError"
            variant="destructive"
            role="alert"
          >
            <AlertCircle class="size-4" />
            <AlertDescription>{{ validationError }}</AlertDescription>
          </Alert>
        </DialogBody>

        <DialogFooter
          standard
          class="justify-between"
        >
          <Button
            type="button"
            variant="outline"
            :disabled="isSaving"
            @click="emit('update:open', false)"
          >
            Batal
          </Button>
          <Button
            type="submit"
            :disabled="isSaving"
          >
            <Loader2
              v-if="isSaving"
              class="size-4 animate-spin"
            />
            {{ isSaving ? 'Menyimpan...' : 'Simpan' }}
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>
</template>
