<script setup lang="ts">
import { FormDialog } from '@mts241alikhlash/ui'
import { toTimeInput, todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { computed, watch } from 'vue'
import { useForm } from '@mts241alikhlash/ui/form'
import {
  tardinessFormSchema,
  toCreateTardinessInput,
  toUpdateTardinessInput,
} from '../schemas/incidentSchema'
import type {
  CreateIncidentInput,
  Incident,
  IncidentDetail,
  IncidentStatus,
  UpdateIncidentInput,
} from '../types'
import TardinessQuickFields from './TardinessQuickFields.vue'

const props = defineProps<{
  open: boolean
  editing: Incident | IncidentDetail | null
  defaultStudentId?: string
  defaultSemesterId?: string
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  create: [payload: CreateIncidentInput]
  update: [payload: { id: string; data: UpdateIncidentInput }]
}>()

const studentLabel = computed(() => {
  if (!props.editing) return ''
  return [
    props.editing.studentNameSnapshot,
    props.editing.studentNisSnapshot
      ? `NIS ${props.editing.studentNisSnapshot}`
      : '',
    props.editing.classroomNameSnapshot ?? '',
  ]
    .filter(Boolean)
    .join(' · ')
})

const { handleSubmit, resetForm } = useForm({
  validationSchema: tardinessFormSchema,
  initialValues: {
    studentId: '',
    occurredOn: todayWib(),
    occurredTime: toTimeInput(new Date()),
    summary: '',
    actionTaken: '',
    status: 'RESOLVED' as IncidentStatus,
  },
})

watch(
  () => [props.open, props.editing, props.defaultStudentId] as const,
  ([isOpen, editing, defaultStudentId]) => {
    if (!isOpen) return
    const formattedTime = toTimeInput(editing?.occurredTime)
    resetForm({
      values: {
        studentId: editing?.studentId ?? defaultStudentId ?? '',
        occurredOn: editing?.occurredOn ?? todayWib(),
        occurredTime:
          formattedTime && formattedTime !== '-'
            ? formattedTime
            : toTimeInput(new Date()),
        summary: editing?.summary ?? '',
        actionTaken: editing?.actionTaken ?? '',
        status: editing?.status ?? 'RESOLVED',
      },
    })
  },
  { immediate: true },
)

const onSubmit = handleSubmit((form) => {
  if (props.editing) {
    emit('update', {
      id: props.editing.id,
      data: toUpdateTardinessInput(form),
    })
    return
  }
  emit('create', toCreateTardinessInput(form, props.defaultSemesterId))
})
</script>

<template>
  <FormDialog
    :open="open"
    :title="editing ? 'Ubah Catatan Kesiangan' : 'Catat Kesiangan Pagi'"
    description="Pencatatan cepat keterlambatan hadir santri untuk diterbitkan Slip Izin Masuk Kelas."
    size="xl"
    submit-label="Simpan"
    submitting-label="Menyimpan..."
    :submitting="submitting"
    :error-message="errorMessage"
    @update:open="emit('update:open', $event)"
    @submit="onSubmit"
  >
    <TardinessQuickFields
      :is-editing="Boolean(editing)"
      :student-label="studentLabel"
      :disabled="submitting"
    />
  </FormDialog>
</template>
