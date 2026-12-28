<script setup lang="ts">
import { AlertCircle } from '@lucide/vue'
import {
  DatePicker,
  AppCombobox,
  type ComboboxOption,
} from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import { Textarea } from '@mts241alikhlash/ui/textarea'

defineProps<{
  isEditing: boolean
  formError: string | null
  canReadStudents: boolean
  canReadAcademicYears: boolean
  studentOptions: ComboboxOption[]
  academicYearOptions: ComboboxOption[]
  fallbackStudentName: string
  fallbackAcademicYearName: string
}>()
</script>

<template>
  <Alert
    v-if="formError"
    variant="destructive"
  >
    <AlertCircle class="size-4" />
    <AlertDescription>{{ formError }}</AlertDescription>
  </Alert>

  <FloatingField
    v-if="canReadStudents && !isEditing"
    v-slot="{ value, handleChange }"
    name="studentId"
    label="Siswa"
    required
    always-float
  >
    <FormControl>
      <AppCombobox
        :model-value="typeof value === 'string' ? value : ''"
        :options="studentOptions"
        placeholder="Pilih Siswa"
        search-placeholder="Cari siswa..."
        empty-text="Siswa tidak ditemukan."
        @update:model-value="(val) => handleChange(val ?? '')"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-else
    name="studentId"
    label="Siswa"
    always-float
  >
    <FormControl>
      <Input
        :model-value="fallbackStudentName"
        disabled
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-if="canReadAcademicYears"
    v-slot="{ value, handleChange }"
    name="academicYearId"
    label="Tahun Ajaran"
    required
    always-float
  >
    <FormControl>
      <AppCombobox
        :model-value="typeof value === 'string' ? value : ''"
        :options="academicYearOptions"
        placeholder="Pilih Tahun Ajaran"
        search-placeholder="Cari tahun ajaran..."
        empty-text="Tahun ajaran tidak ditemukan."
        @update:model-value="(val) => handleChange(val ?? '')"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-else
    name="academicYearId"
    label="Tahun Ajaran"
    always-float
  >
    <FormControl>
      <Input
        :model-value="fallbackAcademicYearName"
        disabled
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-slot="{ value, handleChange }"
    name="graduationDate"
    label="Tanggal Lulus"
    always-float
  >
    <DatePicker
      :model-value="typeof value === 'string' ? value : ''"
      allow-future-dates
      @update:model-value="handleChange"
    />
  </FloatingField>

  <FloatingField
    v-slot="{ componentField }"
    name="certificateNo"
    label="Nomor Ijazah"
  >
    <FormControl>
      <Input
        maxlength="100"
        v-bind="componentField"
      />
    </FormControl>
  </FloatingField>

  <FloatingField
    v-slot="{ componentField }"
    name="note"
    label="Catatan"
  >
    <FormControl>
      <Textarea
        rows="2"
        v-bind="componentField"
      />
    </FormControl>
  </FloatingField>
</template>
