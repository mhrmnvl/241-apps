<script setup lang="ts">
import { ConfirmDialog, FormDialog } from '@mts241alikhlash/ui'
import { AlertCircle } from '@lucide/vue'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Input } from '@mts241alikhlash/ui/input'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { useCurriculumForm } from '../composables/useCurriculumForm'
import type { CurriculumFormValues } from '../schemas/curriculumSchema'
import type { AcademicYearRef, Curriculum } from '../types'

const props = withDefaults(
  defineProps<{
    open: boolean
    academicYears: AcademicYearRef[]
    editData?: Curriculum | null
    submitting?: boolean
    errorMessage?: string | null
  }>(),
  { editData: null, submitting: false, errorMessage: null },
)

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [values: CurriculumFormValues]
}>()

const {
  isEditing,
  academicYearOptions,
  showConfirmAlert,
  onSubmit,
  confirmSave,
} = useCurriculumForm({
  open: () => props.open,
  academicYears: () => props.academicYears,
  editData: () => props.editData,
  onSubmitValues: (values) => emit('submit', values),
})
</script>

<template>
  <FormDialog
    :open="open"
    :title="isEditing ? 'Edit Kurikulum' : 'Tambah Kurikulum Baru'"
    description="Kelola data kurikulum pada tahun ajaran yang berlaku."
    submit-label="Simpan"
    submitting-label="Menyimpan..."
    :submitting="submitting"
    @update:open="emit('update:open', $event)"
    @submit="onSubmit"
  >
    <FloatingField
      v-slot="{ value, handleChange }"
      name="academicYearId"
      label="Tahun Ajaran"
      required
    >
      <Select
        :model-value="typeof value === 'string' ? value : ''"
        disabled
        @update:model-value="handleChange"
      >
        <FormControl>
          <SelectTrigger class="w-full">
            <SelectValue placeholder="Pilih tahun ajaran" />
          </SelectTrigger>
        </FormControl>
        <SelectContent>
          <SelectItem
            v-for="opt in academicYearOptions"
            :key="opt.value"
            :value="opt.value"
          >
            {{ opt.label }}
          </SelectItem>
        </SelectContent>
      </Select>
    </FloatingField>

    <FloatingField
      v-slot="{ componentField }"
      name="name"
      label="Nama Kurikulum"
      required
    >
      <FormControl>
        <Input
          v-bind="componentField"
          :disabled="submitting"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="isActive"
      label="Status"
      required
    >
      <Select
        :model-value="String(Boolean(value))"
        :disabled="submitting"
        @update:model-value="handleChange($event === 'true')"
      >
        <FormControl>
          <SelectTrigger class="w-full">
            <SelectValue placeholder="Pilih status" />
          </SelectTrigger>
        </FormControl>
        <SelectContent>
          <SelectItem value="true">Aktif</SelectItem>
          <SelectItem value="false">Tidak Aktif</SelectItem>
        </SelectContent>
      </Select>
    </FloatingField>

    <Alert
      v-if="errorMessage"
      variant="destructive"
      role="alert"
    >
      <AlertCircle class="size-4" />
      <AlertDescription>{{ errorMessage }}</AlertDescription>
    </Alert>
  </FormDialog>

  <ConfirmDialog
    v-model:open="showConfirmAlert"
    title="Simpan Perubahan?"
    description="Apakah Anda yakin ingin menyimpan perubahan pada data kurikulum ini?"
    confirm-label="Simpan"
    :busy="submitting"
    @confirm="confirmSave"
  />
</template>
