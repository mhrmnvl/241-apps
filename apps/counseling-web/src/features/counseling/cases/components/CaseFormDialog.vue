<script setup lang="ts">
import { FormDialog } from '@mts241alikhlash/ui'
import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { computed, watch } from 'vue'
import { useForm } from '@mts241alikhlash/ui/form'
import type { EmployeeRef } from '@/features/counseling/references/types'
import {
  caseFormSchema,
  toCreateCaseInput,
  toUpdateCaseInput,
} from '../schemas/caseSchema'
import type {
  CaseCategory,
  CaseDetail,
  CaseItem,
  CaseSource,
  CaseStatus,
  CreateCaseInput,
  UpdateCaseInput,
} from '../types'
import CaseFormFields from './CaseFormFields.vue'

const props = defineProps<{
  open: boolean
  editing: CaseItem | CaseDetail | null
  employees: readonly EmployeeRef[]
  defaultStudentId?: string
  defaultSemesterId?: string
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  create: [payload: CreateCaseInput]
  update: [payload: { id: string; data: UpdateCaseInput }]
}>()

const studentLabel = computed(() => {
  if (!props.editing) return ''
  return [
    props.editing.studentName,
    props.editing.studentNis ? `NIS ${props.editing.studentNis}` : '',
    props.editing.classroomName ?? '',
  ]
    .filter(Boolean)
    .join(' · ')
})

const { handleSubmit, resetForm } = useForm({
  validationSchema: caseFormSchema,
  initialValues: {
    studentId: '',
    category: 'DISCIPLINE' as CaseCategory,
    source: 'STUDENT_AFFAIRS' as CaseSource,
    title: '',
    summary: '',
    status: 'OPEN' as CaseStatus,
    assignedCounselorUserId: '',
    openedOn: todayWib(),
  },
})

watch(
  () => [props.open, props.editing, props.defaultStudentId] as const,
  ([isOpen, editing, defaultStudentId]) => {
    if (!isOpen) return
    resetForm({
      values: {
        studentId: editing?.studentId ?? defaultStudentId ?? '',
        category: editing?.category ?? 'DISCIPLINE',
        source: editing?.source ?? 'STUDENT_AFFAIRS',
        title: editing?.title ?? '',
        summary: editing?.summary ?? '',
        status: editing?.status ?? 'OPEN',
        assignedCounselorUserId: editing?.assignedCounselorUserId ?? '',
        openedOn: editing?.openedOn ?? todayWib(),
      },
    })
  },
  { immediate: true },
)

const onSubmit = handleSubmit((form) => {
  if (props.editing) {
    emit('update', {
      id: props.editing.id,
      data: toUpdateCaseInput(form),
    })
    return
  }
  emit('create', toCreateCaseInput(form, props.defaultSemesterId))
})
</script>

<template>
  <FormDialog
    :open="open"
    :title="editing ? 'Ubah Kasus Konseling' : 'Buka Kasus Konseling'"
    description="Kelola data kasus pembinaan santri. Catatan sesi konseling rahasia dicatat terpisah pada detail kasus."
    size="xl"
    submit-label="Simpan"
    submitting-label="Menyimpan..."
    :submitting="submitting"
    :error-message="errorMessage"
    @update:open="emit('update:open', $event)"
    @submit="onSubmit"
  >
    <CaseFormFields
      :is-editing="Boolean(editing)"
      :student-label="studentLabel"
      :employees="employees"
      :disabled="submitting"
    />
  </FormDialog>
</template>
