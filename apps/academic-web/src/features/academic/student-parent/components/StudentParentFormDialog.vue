<script setup lang="ts">
import { FormDialog } from '@mts241alikhlash/ui'
import { computed, watch } from 'vue'
import type { ComboboxOption } from '@mts241alikhlash/ui'
import { toTypedSchema, useForm } from '@mts241alikhlash/ui/form'
import type { Parent, ParentRelation } from '@/features/academic/parent'
import type { StudentRosterItem } from '@/features/academic/shared/roster/rosterApi'
import { studentParentFormSchema } from '../schemas/studentParentSchema'
import type { CreateStudentParentPayload, StudentParent } from '../types'
import StudentParentFormFields from './StudentParentFormFields.vue'

const props = defineProps<{
  open: boolean
  editData: StudentParent | null
  formError: string | null
  isSaving: boolean
  students: StudentRosterItem[]
  parents: Parent[]
  canReadStudents: boolean
  canReadParents: boolean
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  save: [payload: CreateStudentParentPayload]
}>()

const isEditing = computed(() => Boolean(props.editData))

const open = computed({
  get: () => props.open,
  set: (val: boolean) => emit('update:open', val),
})

const studentOptions = computed<ComboboxOption[]>(() =>
  props.students.map((s) => ({
    value: s.id,
    label: `${s.user.profile?.name ?? s.nis} (${s.nisn})`,
  })),
)

const parentOptions = computed<ComboboxOption[]>(() =>
  props.parents.map((p) => ({
    value: p.id,
    label: p.personal ? `${p.name} (NIK: ${p.personal.nik})` : p.name,
  })),
)

const { handleSubmit, resetForm, setFieldValue } = useForm({
  validationSchema: toTypedSchema(studentParentFormSchema),
  initialValues: {
    studentId: '',
    parentId: '',
    relation: 'FATHER' as ParentRelation,
    isPrimary: false,
  },
})

watch(
  () => [props.open, props.editData] as const,
  ([isOpen, data]) => {
    if (!isOpen) return
    if (data) {
      resetForm({
        values: {
          studentId: data.studentId,
          parentId: data.parentId,
          relation: data.relation,
          isPrimary: data.isPrimary,
        },
      })
    } else {
      resetForm()
    }
  },
  { immediate: true },
)

const onSubmit = handleSubmit((values) => {
  emit('save', {
    studentId: values.studentId,
    parentId: values.parentId,
    relation: values.relation,
    isPrimary: values.isPrimary,
  })
})
</script>

<template>
  <FormDialog
    v-model:open="open"
    :title="isEditing ? 'Edit Relasi Orang Tua' : 'Tambah Relasi Orang Tua'"
    :description="
      isEditing
        ? 'Ubah hubungan atau status wali utama.'
        : 'Hubungkan data siswa dengan data orang tua/wali.'
    "
    submit-label="Simpan"
    submitting-label="Menyimpan..."
    :submitting="isSaving"
    :submit-disabled="!isEditing && (!canReadStudents || !canReadParents)"
    @submit="onSubmit"
  >
    <StudentParentFormFields
      :is-editing="isEditing"
      :form-error="formError"
      :is-saving="isSaving"
      :can-read-students="canReadStudents"
      :can-read-parents="canReadParents"
      :student-options="studentOptions"
      :parent-options="parentOptions"
      :fallback-student-name="editData?.student?.user?.profile?.name ?? '-'"
      :fallback-parent-name="editData?.parent?.name ?? '-'"
      @set-is-primary="(val) => setFieldValue('isPrimary', val)"
    />
  </FormDialog>
</template>
