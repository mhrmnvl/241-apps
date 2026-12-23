<script setup lang="ts">
import { FormDialog } from '@mts241alikhlash/ui'
import { toTimeInput, todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { watch } from 'vue'
import { useForm } from '@mts241alikhlash/ui/form'
import type { EmployeeRef } from '@/features/counseling/references/types'
import {
  sessionFormSchema,
  toCreateSessionInput,
  toUpdateSessionInput,
} from '../schemas/caseSchema'
import type {
  CounselingSession,
  CreateSessionInput,
  SessionMethod,
  UpdateSessionInput,
} from '../types'
import SessionFormFields from './SessionFormFields.vue'

const props = defineProps<{
  open: boolean
  editing: CounselingSession | null
  employees: readonly EmployeeRef[]
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  create: [payload: CreateSessionInput]
  update: [payload: { sessionId: string; data: UpdateSessionInput }]
}>()

const { handleSubmit, resetForm } = useForm({
  validationSchema: sessionFormSchema,
  initialValues: {
    sessionDate: todayWib(),
    sessionTime: '',
    method: 'INDIVIDUAL' as SessionMethod,
    location: '',
    attendeesSummary: '',
    confidentialNotes: '',
    assessment: '',
    actionPlan: '',
    nextFollowUpDate: '',
    counselorUserId: '',
  },
})

watch(
  () => [props.open, props.editing] as const,
  ([isOpen, editing]) => {
    if (!isOpen) return
    const formattedTime = toTimeInput(editing?.sessionTime)
    resetForm({
      values: {
        sessionDate: editing?.sessionDate ?? todayWib(),
        sessionTime: formattedTime,
        method: editing?.method ?? 'INDIVIDUAL',
        location: editing?.location ?? '',
        attendeesSummary: editing?.attendeesSummary ?? '',
        confidentialNotes: editing?.confidentialNotes ?? '',
        assessment: editing?.assessment ?? '',
        actionPlan: editing?.actionPlan ?? '',
        nextFollowUpDate: editing?.nextFollowUpDate ?? '',
        counselorUserId: editing?.counselorUserId ?? '',
      },
    })
  },
  { immediate: true },
)

const onSubmit = handleSubmit((form) => {
  if (props.editing) {
    emit('update', {
      sessionId: props.editing.id,
      data: toUpdateSessionInput(form),
    })
    return
  }
  emit('create', toCreateSessionInput(form))
})
</script>

<template>
  <FormDialog
    :open="open"
    :title="editing ? 'Ubah Catatan Sesi BK' : 'Tambah Catatan Sesi BK'"
    description="Catatan sesi konseling bersifat rahasia dan hanya dapat diakses oleh petugas berwenang."
    size="xl"
    submit-label="Simpan"
    submitting-label="Menyimpan..."
    :submitting="submitting"
    :error-message="errorMessage"
    @update:open="emit('update:open', $event)"
    @submit="onSubmit"
  >
    <SessionFormFields
      :employees="employees"
      :disabled="submitting"
    />
  </FormDialog>
</template>
