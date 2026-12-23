<script setup lang="ts">
import { FormDialog } from '@mts241alikhlash/ui'
import { toTimeInput, todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { computed, watch } from 'vue'
import { useForm } from '@mts241alikhlash/ui/form'
import {
  gatePassFormSchema,
  toCreateGatePassInput,
  toUpdateGatePassInput,
} from '../schemas/gatePassSchema'
import type {
  CreateGatePassInput,
  GatePass,
  GatePassDirection,
  GatePassReasonCategory,
  UpdateGatePassInput,
} from '../types'
import GatePassFormFields from './GatePassFormFields.vue'

const props = defineProps<{
  open: boolean
  editing: GatePass | null
  defaultStudentId?: string
  defaultSemesterId?: string
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  create: [payload: CreateGatePassInput]
  update: [payload: { id: string; data: UpdateGatePassInput }]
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

const canChangeDirection = computed(
  () =>
    !props.editing ||
    props.editing.status === 'OUT' ||
    props.editing.status === 'COMPLETED',
)

const { handleSubmit, resetForm, values } = useForm({
  validationSchema: gatePassFormSchema,
  initialValues: {
    studentId: '',
    passDate: todayWib(),
    direction: 'EXIT_RETURN' as GatePassDirection,
    reasonCategory: 'FAMILY' as GatePassReasonCategory,
    reason: '',
    departureTime: toTimeInput(new Date()),
    expectedReturnTime: '',
    pickupPersonName: '',
    pickupPersonRelation: '',
    notes: '',
  },
})

watch(
  () => [props.open, props.editing, props.defaultStudentId] as const,
  ([isOpen, editing, defaultStudentId]) => {
    if (!isOpen) return
    resetForm({
      values: {
        studentId: editing?.studentId ?? defaultStudentId ?? '',
        passDate: editing?.passDate ?? todayWib(),
        direction: editing?.direction ?? 'EXIT_RETURN',
        reasonCategory: editing?.reasonCategory ?? 'FAMILY',
        reason: editing?.reason ?? '',
        departureTime:
          toTimeInput(editing?.departureTime) || toTimeInput(new Date()),
        expectedReturnTime: toTimeInput(editing?.expectedReturnTime),
        pickupPersonName: editing?.pickupPersonName ?? '',
        pickupPersonRelation: editing?.pickupPersonRelation ?? '',
        notes: editing?.notes ?? '',
      },
    })
  },
  { immediate: true },
)

const onSubmit = handleSubmit((form) => {
  if (props.editing) {
    emit('update', {
      id: props.editing.id,
      data: toUpdateGatePassInput(
        form,
        props.editing.direction,
        canChangeDirection.value,
      ),
    })
    return
  }
  emit('create', toCreateGatePassInput(form, props.defaultSemesterId))
})
</script>

<template>
  <FormDialog
    :open="open"
    :title="editing ? 'Ubah Catatan Izin Keluar' : 'Catat Izin Keluar-Masuk'"
    description="Catat izin keluar sementara atau pulang awal santri beserta jam keluar dan data penjemput."
    size="xl"
    submit-label="Simpan"
    submitting-label="Menyimpan..."
    :submitting="submitting"
    :error-message="errorMessage"
    @update:open="emit('update:open', $event)"
    @submit="onSubmit"
  >
    <GatePassFormFields
      :is-editing="Boolean(editing)"
      :can-change-direction="canChangeDirection"
      :direction="values.direction"
      :student-label="studentLabel"
      :disabled="submitting"
    />
  </FormDialog>
</template>
