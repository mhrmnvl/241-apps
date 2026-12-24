<script setup lang="ts">
import { ConfirmDialog, FormDialog } from '@mts241alikhlash/ui'
import { AlertCircle } from '@lucide/vue'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import type { AcademicYear } from '@/features/academic/academic-year'
import type { Grade } from '@/features/academic/grade'
import { useClassroomForm } from '../composables/useClassroomForm'
import type { ClassroomFormValues } from '../schemas/classroomSchemas'
import type { Classroom } from '../types'
import ClassroomFormFields from './ClassroomFormFields.vue'

const props = withDefaults(
  defineProps<{
    open: boolean
    academicYears: AcademicYear[]
    grades: Grade[]
    editData?: Classroom | null
    submitting?: boolean
    errorMessage?: string | null
  }>(),
  { editData: null, submitting: false, errorMessage: null },
)

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [values: ClassroomFormValues]
}>()

const { isEditing, showConfirmAlert, onSubmit, confirmSave } = useClassroomForm(
  {
    open: () => props.open,
    academicYears: () => props.academicYears,
    editData: () => props.editData,
    onSubmitValues: (values) => emit('submit', values),
  },
)
</script>

<template>
  <FormDialog
    :open="open"
    :title="isEditing ? 'Ubah Kelas' : 'Tambah Kelas Baru'"
    description="Lengkapi informasi tingkat, kode, kapasitas, dan status kelas."
    size="xl"
    submit-label="Simpan"
    submitting-label="Menyimpan..."
    :submitting="submitting"
    @update:open="emit('update:open', $event)"
    @submit="onSubmit"
  >
    <ClassroomFormFields
      :academic-years="academicYears"
      :grades="grades"
      :submitting="submitting"
    />

    <Alert
      v-if="errorMessage"
      variant="destructive"
      role="alert"
    >
      <AlertCircle class="size-4" />
      <AlertTitle>Kesalahan Sistem</AlertTitle>
      <AlertDescription>{{ errorMessage }}</AlertDescription>
    </Alert>
  </FormDialog>

  <ConfirmDialog
    v-model:open="showConfirmAlert"
    title="Simpan Perubahan?"
    description="Apakah Anda yakin ingin menyimpan perubahan pada data kelas ini?"
    confirm-label="Simpan"
    :busy="submitting"
    @confirm="confirmSave"
  />
</template>
