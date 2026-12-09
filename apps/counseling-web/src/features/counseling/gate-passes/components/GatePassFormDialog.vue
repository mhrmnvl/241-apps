<script setup lang="ts">
import { computed, watch } from 'vue'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import { useForm } from '@mts241alikhlash/ui/form'
import { formatTimeHm, nowJakartaHm, todayJakartaIso } from '@/shared/format'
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
    passDate: todayJakartaIso(),
    direction: 'EXIT_RETURN' as GatePassDirection,
    reasonCategory: 'FAMILY' as GatePassReasonCategory,
    reason: '',
    departureTime: nowJakartaHm(),
    expectedReturnTime: '',
    pickupPersonName: '',
    pickupPersonRelation: '',
    notes: '',
  },
})

function hmOrEmpty(raw: string | null | undefined): string {
  const formatted = formatTimeHm(raw)
  return formatted === '-' ? '' : formatted
}

watch(
  () => [props.open, props.editing, props.defaultStudentId] as const,
  ([isOpen, editing, defaultStudentId]) => {
    if (!isOpen) return
    resetForm({
      values: {
        studentId: editing?.studentId ?? defaultStudentId ?? '',
        passDate: editing?.passDate ?? todayJakartaIso(),
        direction: editing?.direction ?? 'EXIT_RETURN',
        reasonCategory: editing?.reasonCategory ?? 'FAMILY',
        reason: editing?.reason ?? '',
        departureTime: hmOrEmpty(editing?.departureTime) || nowJakartaHm(),
        expectedReturnTime: hmOrEmpty(editing?.expectedReturnTime),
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
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="xl">
      <DialogHeader standard>
        <DialogTitle>
          {{ editing ? 'Ubah Catatan Izin Keluar' : 'Catat Izin Keluar-Masuk' }}
        </DialogTitle>
        <DialogDescription>
          Catat izin keluar sementara atau pulang awal santri beserta jam keluar
          dan data penjemput.
        </DialogDescription>
      </DialogHeader>

      <form
        class="flex min-h-0 flex-1 flex-col"
        @submit.prevent="onSubmit"
      >
        <DialogBody class="space-y-4">
          <Alert
            v-if="errorMessage"
            variant="destructive"
            role="alert"
          >
            <AlertDescription>{{ errorMessage }}</AlertDescription>
          </Alert>

          <GatePassFormFields
            :is-editing="Boolean(editing)"
            :can-change-direction="canChangeDirection"
            :direction="values.direction"
            :student-label="studentLabel"
            :disabled="submitting"
          />
        </DialogBody>

        <DialogFooter
          standard
          class="justify-between"
        >
          <Button
            type="button"
            variant="outline"
            :disabled="submitting"
            @click="emit('update:open', false)"
          >
            Batal
          </Button>
          <Button
            type="submit"
            :disabled="submitting"
          >
            {{ submitting ? 'Menyimpan...' : 'Simpan' }}
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>
</template>
