<script setup lang="ts">
import { watch } from 'vue'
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
import type { EmployeeRef } from '@/features/counseling/references/types'
import { formatTimeHm, todayJakartaIso } from '@/shared/format'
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
    sessionDate: todayJakartaIso(),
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
    const formattedTime = editing?.sessionTime
      ? formatTimeHm(editing.sessionTime)
      : ''
    resetForm({
      values: {
        sessionDate: editing?.sessionDate ?? todayJakartaIso(),
        sessionTime: formattedTime === '-' ? '' : formattedTime,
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
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="xl">
      <DialogHeader standard>
        <DialogTitle>
          {{ editing ? 'Ubah Catatan Sesi BK' : 'Tambah Catatan Sesi BK' }}
        </DialogTitle>
        <DialogDescription>
          Catatan sesi konseling bersifat rahasia dan hanya dapat diakses oleh
          petugas berwenang.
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

          <SessionFormFields
            :employees="employees"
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
