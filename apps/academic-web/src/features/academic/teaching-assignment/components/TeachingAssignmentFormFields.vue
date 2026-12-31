<script setup lang="ts">
import { computed } from 'vue'
import { AlertCircle } from '@lucide/vue'
import { AppCombobox } from '@mts241alikhlash/ui'
import type { ComboboxOption } from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Checkbox } from '@mts241alikhlash/ui/checkbox'
import {
  FloatingField,
  FormControl,
  FormField,
  FormItem,
  FormMessage,
} from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { Label } from '@mts241alikhlash/ui/label'

const props = defineProps<{
  isEditing: boolean
  scopeLocked: boolean
  canReadEmployees: boolean
  fallbackEmployeeLabel: string
  employeeOptions: ComboboxOption[]
  subjectOptions: ComboboxOption[]
  classroomOptions: ComboboxOption[]
  semesterOptions: ComboboxOption[]
  submitting: boolean
}>()

const subjectEmptyText = computed(() =>
  props.subjectOptions.length === 0
    ? 'Belum ada mata pelajaran di kurikulum aktif. Tambahkan lewat Kurikulum > Mata Pelajaran.'
    : 'Mata pelajaran tidak ditemukan.',
)

function toStringList(value: unknown): string[] {
  return Array.isArray(value)
    ? value.filter((item): item is string => typeof item === 'string')
    : []
}

function toggleClassroom(
  list: string[],
  classroomId: string,
  checked: boolean,
): string[] {
  if (checked) {
    return list.includes(classroomId) ? list : [...list, classroomId]
  }
  return list.filter((id) => id !== classroomId)
}
</script>

<template>
  <Alert
    v-if="!canReadEmployees"
    role="status"
  >
    <AlertCircle class="size-4" />
    <AlertDescription>
      Daftar guru tidak dapat dimuat karena akun Anda tidak memiliki izin
      membaca data pegawai.
    </AlertDescription>
  </Alert>

  <FloatingField
    v-if="canReadEmployees"
    v-slot="{ value, handleChange }"
    name="employeeId"
    label="Guru Pengampu"
    required
    always-float
  >
    <FormControl>
      <AppCombobox
        :model-value="typeof value === 'string' ? value : ''"
        :options="employeeOptions"
        placeholder="Pilih Guru Pengampu"
        search-placeholder="Cari guru..."
        empty-text="Guru tidak ditemukan."
        :disabled="submitting"
        @update:model-value="(val) => handleChange(val ?? '')"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-else
    name="employeeId"
    label="Guru Pengampu"
    always-float
  >
    <FormControl>
      <Input
        :model-value="fallbackEmployeeLabel || '-'"
        disabled
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-slot="{ value, handleChange }"
    name="subjectId"
    label="Mata Pelajaran"
    required
    always-float
  >
    <FormControl>
      <AppCombobox
        :model-value="typeof value === 'string' ? value : ''"
        :options="subjectOptions"
        placeholder="Pilih Mata Pelajaran"
        search-placeholder="Cari mata pelajaran..."
        :empty-text="subjectEmptyText"
        :disabled="submitting || scopeLocked"
        @update:model-value="(val) => handleChange(val ?? '')"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-if="isEditing"
    v-slot="{ rawValue, handleChange }"
    name="classroomIds"
    label="Kelas"
    required
    always-float
  >
    <FormControl>
      <AppCombobox
        :model-value="toStringList(rawValue)[0] ?? ''"
        :options="classroomOptions"
        placeholder="Pilih Kelas"
        search-placeholder="Cari kelas..."
        empty-text="Kelas tidak ditemukan."
        :disabled="submitting || scopeLocked"
        @update:model-value="(val) => handleChange(val ? [val] : [])"
      />
    </FormControl>
  </FloatingField>

  <FormField
    v-else
    v-slot="{ rawValue, handleChange }"
    name="classroomIds"
  >
    <FormItem>
      <Label>Kelas <span class="text-destructive">*</span></Label>
      <FormControl>
        <div
          class="grid max-h-52 grid-cols-2 gap-1.5 overflow-y-auto rounded-md border p-3"
        >
          <label
            v-for="opt in classroomOptions"
            :key="opt.value"
            class="flex cursor-pointer items-center gap-2 rounded-sm px-1.5 py-1 text-sm hover:bg-muted/60"
          >
            <Checkbox
              :model-value="toStringList(rawValue).includes(opt.value)"
              :disabled="submitting"
              @update:model-value="
                (checked) =>
                  handleChange(
                    toggleClassroom(
                      toStringList(rawValue),
                      opt.value,
                      checked === true,
                    ),
                  )
              "
            />
            <span>{{ opt.label }}</span>
          </label>
          <p
            v-if="classroomOptions.length === 0"
            class="col-span-2 text-xs text-muted-foreground"
          >
            Belum ada kelas pada tahun ajaran aktif.
          </p>
        </div>
      </FormControl>
      <p class="text-xs text-muted-foreground">
        Pilih beberapa kelas sekaligus: satu penugasan dibuat per kelas, dan
        kelas yang sudah ada akan dilewati.
      </p>
      <FormMessage />
    </FormItem>
  </FormField>

  <FloatingField
    v-slot="{ value, handleChange }"
    name="semesterId"
    label="Semester"
    required
    always-float
  >
    <FormControl>
      <AppCombobox
        :model-value="typeof value === 'string' ? value : ''"
        :options="semesterOptions"
        placeholder="Pilih Semester"
        search-placeholder="Cari semester..."
        empty-text="Semester tidak ditemukan."
        :disabled="submitting || scopeLocked"
        @update:model-value="(val) => handleChange(val ?? '')"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-if="isEditing"
    v-slot="{ componentField }"
    name="passingScore"
    label="KKM Kelas Ini"
  >
    <div class="space-y-1">
      <FormControl>
        <Input
          type="number"
          min="0"
          max="100"
          v-bind="componentField"
          :disabled="submitting"
        />
      </FormControl>
      <p class="text-xs text-muted-foreground">
        Kosongkan untuk mengikuti KKM yang ditetapkan kurikulum. Isi hanya jika
        kelas ini memang dinilai dengan batas berbeda.
      </p>
    </div>
  </FloatingField>
</template>
