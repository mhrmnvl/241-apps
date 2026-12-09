<script setup lang="ts">
import { computed, watch } from 'vue'
import { useForm } from '@mts241alikhlash/ui/form'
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
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import type { EthicsRule } from '@/features/counseling/ethics/types'
import { formatTimeHm, todayJakartaIso } from '@/shared/format'
import {
  toCreateViolationInput,
  toUpdateViolationInput,
  violationFormSchema,
} from '../schemas/incidentSchema'
import type {
  CreateIncidentInput,
  EthicsSeverity,
  IncidentDetail,
  IncidentStatus,
  UpdateIncidentInput,
} from '../types'
import IncidentFormFields from './IncidentFormFields.vue'

const props = defineProps<{
  open: boolean
  editing: IncidentDetail | null
  isEditMode?: boolean
  loading?: boolean
  loadError?: string | null
  ethicsRules: readonly EthicsRule[]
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

const dialogEditMode = computed(() =>
  Boolean(props.editing ?? props.isEditMode),
)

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

const { handleSubmit, resetForm, values, setFieldValue } = useForm({
  validationSchema: violationFormSchema,
  initialValues: {
    studentId: '',
    ethicsRuleId: '',
    occurredOn: todayJakartaIso(),
    occurredTime: '',
    severity: 'LIGHT' as EthicsSeverity,
    points: 0,
    summary: '',
    chronology: '',
    location: '',
    actionTaken: '',
    status: 'OPEN' as IncidentStatus,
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
        ethicsRuleId: editing?.ethicsRuleId ?? '',
        occurredOn: editing?.occurredOn ?? todayJakartaIso(),
        occurredTime: formattedTime === '-' ? '' : formattedTime,
        severity: editing?.severity ?? 'LIGHT',
        points: editing?.points ?? 0,
        summary: editing?.summary ?? '',
        chronology: editing?.chronology ?? '',
        location: editing?.location ?? '',
        actionTaken: editing?.actionTaken ?? '',
        status: editing?.status ?? 'OPEN',
      },
    })
  },
  { immediate: true },
)

function onRuleSelected(ruleId: string) {
  if (!ruleId) return
  const matched = props.ethicsRules.find((r) => r.id === ruleId)
  if (!matched) return
  setFieldValue('severity', matched.severity)
  setFieldValue('points', matched.points)
  if (!values.summary.trim()) {
    setFieldValue('summary', matched.title)
  }
  if (!values.actionTaken.trim() && matched.defaultSanction) {
    setFieldValue('actionTaken', matched.defaultSanction)
  }
}

const onSubmit = handleSubmit((form) => {
  if (props.editing) {
    emit('update', {
      id: props.editing.id,
      data: toUpdateViolationInput(form),
    })
    return
  }
  if (dialogEditMode.value) return
  emit('create', toCreateViolationInput(form, props.defaultSemesterId))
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
          {{
            dialogEditMode ? 'Ubah Catatan Pelanggaran' : 'Catat Pelanggaran'
          }}
        </DialogTitle>
        <DialogDescription>
          Catat pelanggaran tata tertib santri beserta rujukan pasal kode etik
          dan poin pelanggaran.
        </DialogDescription>
      </DialogHeader>

      <form
        class="flex min-h-0 flex-1 flex-col"
        @submit.prevent="onSubmit"
      >
        <DialogBody class="space-y-4">
          <Alert
            v-if="loadError || errorMessage"
            variant="destructive"
            role="alert"
          >
            <AlertDescription>{{ loadError || errorMessage }}</AlertDescription>
          </Alert>

          <div
            v-if="loading"
            class="space-y-3"
          >
            <Skeleton class="h-10 w-full" />
            <Skeleton class="h-10 w-full" />
            <Skeleton class="h-24 w-full" />
          </div>

          <IncidentFormFields
            v-else-if="!loadError"
            :is-editing="dialogEditMode"
            :student-label="studentLabel"
            :ethics-rules="ethicsRules"
            :disabled="submitting"
            @rule-selected="onRuleSelected"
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
            :disabled="submitting || loading || Boolean(loadError)"
          >
            {{ submitting ? 'Menyimpan...' : 'Simpan' }}
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>
</template>
