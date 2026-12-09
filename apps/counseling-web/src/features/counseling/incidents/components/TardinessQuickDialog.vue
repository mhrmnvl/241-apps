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
    occurredOn: todayJakartaIso(),
    occurredTime: nowJakartaHm(),
    summary: '',
    actionTaken: '',
    status: 'RESOLVED' as IncidentStatus,
  },
})

watch(
  () => [props.open, props.editing, props.defaultStudentId] as const,
  ([isOpen, editing, defaultStudentId]) => {
    if (!isOpen) return
    const formattedTime = editing?.occurredTime
      ? formatTimeHm(editing.occurredTime)
      : ''
    resetForm({
      values: {
        studentId: editing?.studentId ?? defaultStudentId ?? '',
        occurredOn: editing?.occurredOn ?? todayJakartaIso(),
        occurredTime:
          formattedTime && formattedTime !== '-'
            ? formattedTime
            : nowJakartaHm(),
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
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="xl">
      <DialogHeader standard>
        <DialogTitle>
          {{ editing ? 'Ubah Catatan Kesiangan' : 'Catat Kesiangan Pagi' }}
        </DialogTitle>
        <DialogDescription>
          Pencatatan cepat keterlambatan hadir santri untuk diterbitkan Slip
          Izin Masuk Kelas.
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

          <TardinessQuickFields
            :is-editing="Boolean(editing)"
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
