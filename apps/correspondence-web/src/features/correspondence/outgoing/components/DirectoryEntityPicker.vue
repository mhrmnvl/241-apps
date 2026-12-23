<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { AlertTriangle, Users } from '@lucide/vue'
import { SearchInput } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import type { TemplateEntitySource } from '@/features/correspondence/templates/types'
import { useDirectoryLookup } from '../composables/useDirectoryLookup'
import type {
  EmployeeLookupItem,
  SelectedEmployeeEntry,
  DirectoryEmployeePayload,
  DirectoryEmployeesTablePayload,
  DirectoryLookupMode,
  DirectoryStudentPayload,
  StudentLookupItem,
} from '../types'
import {
  buildEmployeePayload,
  buildEmployeesTablePayload,
  buildStudentPayload,
} from '../utils/directoryPayloads'
import DirectoryEmployeeList from './DirectoryEmployeeList.vue'
import DirectoryMultiEmployeeList from './DirectoryMultiEmployeeList.vue'
import DirectoryStudentList from './DirectoryStudentList.vue'

const props = withDefaults(
  defineProps<{
    entitySource?: TemplateEntitySource
    disabled?: boolean
  }>(),
  {
    entitySource: 'NONE',
    disabled: false,
  },
)

const emit = defineEmits<{
  'apply-student': [payload: DirectoryStudentPayload]
  'apply-employee': [payload: DirectoryEmployeePayload]
  'apply-employees-table': [payload: DirectoryEmployeesTablePayload]
  degraded: [value: boolean]
}>()

const activeMode = ref<DirectoryLookupMode>(
  props.entitySource === 'NONE' ? 'STUDENT' : props.entitySource,
)
const searchTerm = ref('')
const selectedEmployees = ref<Record<string, SelectedEmployeeEntry>>({})

watch(
  () => props.entitySource,
  (next) => {
    if (next !== 'NONE') activeMode.value = next
  },
)

const { students, employees, isPending, degraded } = useDirectoryLookup(
  computed(() => activeMode.value),
  computed(() => searchTerm.value),
)

watch(
  degraded,
  (val) => {
    emit('degraded', val)
  },
  { immediate: true },
)

const selectedEmployeeList = computed(() =>
  Object.values(selectedEmployees.value),
)

function selectStudent(student: StudentLookupItem): void {
  if (!props.disabled) emit('apply-student', buildStudentPayload(student))
}

function selectEmployee(employee: EmployeeLookupItem): void {
  if (!props.disabled) emit('apply-employee', buildEmployeePayload(employee))
}

function toggleEmployeeSelection(employee: EmployeeLookupItem): void {
  if (props.disabled) return
  const next = { ...selectedEmployees.value }
  if (next[employee.id]) delete next[employee.id]
  else next[employee.id] = { item: employee, role: '' }
  selectedEmployees.value = next
}

function updateEmployeeRole(id: string, value: string | number): void {
  const entry = selectedEmployees.value[id]
  if (!entry) return
  selectedEmployees.value = {
    ...selectedEmployees.value,
    [id]: { ...entry, role: String(value) },
  }
}

function applyEmployeesTable(): void {
  if (props.disabled || selectedEmployeeList.value.length === 0) return
  emit(
    'apply-employees-table',
    buildEmployeesTablePayload(selectedEmployeeList.value),
  )
}

const MODE_OPTIONS: readonly { value: DirectoryLookupMode; label: string }[] = [
  { value: 'STUDENT', label: '1 Santri' },
  { value: 'EMPLOYEE', label: '1 Pegawai' },
  { value: 'EMPLOYEES_MULTI', label: 'Banyak Pegawai' },
]
</script>

<template>
  <div
    class="space-y-3 rounded-md border bg-muted/20 p-3"
    data-testid="directory-entity-picker"
  >
    <div class="flex flex-wrap items-center justify-between gap-2">
      <div class="flex items-center gap-1.5 text-control font-semibold">
        <Users
          class="size-4 text-muted-foreground"
          aria-hidden="true"
        />
        <span>Ambil Data SIAKAD</span>
      </div>
      <div class="flex flex-wrap gap-1">
        <Button
          v-for="opt in MODE_OPTIONS"
          :key="opt.value"
          type="button"
          size="xs"
          :variant="activeMode === opt.value ? 'default' : 'outline'"
          :disabled="disabled"
          :data-testid="`directory-mode-${opt.value}`"
          @click="activeMode = opt.value"
        >
          {{ opt.label }}
        </Button>
      </div>
    </div>

    <Alert
      v-if="degraded"
      data-testid="directory-degraded-alert"
      class="border-warning/30 bg-warning/10 text-warning"
    >
      <AlertTriangle class="size-4" />
      <AlertTitle>Koneksi SIAKAD terbatas</AlertTitle>
      <AlertDescription>
        Data SIAKAD sedang terganggu. Anda tetap dapat mengetik isi surat dan
        data penerima secara manual.
      </AlertDescription>
    </Alert>

    <SearchInput
      v-model="searchTerm"
      class="w-full sm:w-full"
      :disabled="disabled"
      :label="
        activeMode === 'STUDENT'
          ? 'Cari nama atau NIS santri'
          : 'Cari nama atau NIP pegawai'
      "
    />

    <p
      v-if="isPending"
      class="text-control text-muted-foreground"
    >
      Mencari data SIAKAD...
    </p>

    <DirectoryStudentList
      v-else-if="activeMode === 'STUDENT'"
      :students="students"
      :disabled="disabled"
      @select="selectStudent"
    />

    <DirectoryEmployeeList
      v-else-if="activeMode === 'EMPLOYEE'"
      :employees="employees"
      :disabled="disabled"
      @select="selectEmployee"
    />

    <DirectoryMultiEmployeeList
      v-else
      :employees="employees"
      :selected-employees="selectedEmployees"
      :selected-count="selectedEmployeeList.length"
      :disabled="disabled"
      @toggle="toggleEmployeeSelection"
      @update-role="updateEmployeeRole"
      @apply="applyEmployeesTable"
    />
  </div>
</template>
