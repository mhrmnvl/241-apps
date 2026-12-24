<script setup lang="ts">
import { computed, ref, useId, watch } from 'vue'
import { AlertCircle } from '@lucide/vue'
import * as z from 'zod'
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
import {
  FloatingField,
  FormControl,
  toTypedSchema,
  useForm,
} from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import { examRoomService } from '../services/examRoomService'
import type { RoomMonitorParticipant } from '../types'
import { reasonLabel } from '@/features/exam-schedule/types'

const REASONS = ['SICK', 'PERMITTED', 'ABSENT'] as const

const props = defineProps<{
  open: boolean
  roomId: string
  slotId: string
  participant: RoomMonitorParticipant | null
}>()

const emit = defineEmits<{ 'update:open': [value: boolean]; saved: [] }>()

const formId = useId()
const busy = ref(false)
const error = ref<string | null>(null)

const schema = toTypedSchema(
  z.object({
    reason: z.enum(REASONS, { error: 'Alasan wajib dipilih' }),
    note: z.string().trim().max(200, 'Catatan maksimal 200 karakter'),
  }),
)

const { handleSubmit, resetForm } = useForm({
  validationSchema: schema,
  initialValues: { reason: 'SICK' as (typeof REASONS)[number], note: '' },
})

const studentName = computed(() => props.participant?.studentName ?? 'Siswa')

const submit = handleSubmit(async (values) => {
  const target = props.participant
  if (!target || busy.value) return
  if (props.slotId === '') {
    error.value = 'Slot pengawas ruangan belum tersedia.'
    return
  }
  busy.value = true
  error.value = null
  const result = await examRoomService.recordAbsence(
    props.roomId,
    props.slotId,
    {
      studentId: target.studentId,
      scheduleId: target.scheduleId,
      reason: values.reason,
      ...(values.note === '' ? {} : { note: values.note }),
    },
  )
  busy.value = false
  if (result.success) {
    emit('saved')
    emit('update:open', false)
  } else {
    error.value = result.error
  }
})

watch(
  () => props.open,
  (open) => {
    if (!open) return
    resetForm({ values: { reason: 'SICK', note: '' } })
    error.value = null
  },
)
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Catat Ketidakhadiran</DialogTitle>
        <DialogDescription>
          {{ studentName }}. Alasan ini mengalir ke kandidat ujian susulan.
        </DialogDescription>
      </DialogHeader>
      <DialogBody>
        <form
          :id="formId"
          class="space-y-4"
          @submit.prevent="submit"
        >
          <Alert
            v-if="error"
            variant="destructive"
          >
            <AlertCircle class="size-4" />
            <AlertDescription>{{ error }}</AlertDescription>
          </Alert>
          <FloatingField
            v-slot="{ value, handleChange }"
            name="reason"
            label="Alasan"
            required
          >
            <Select
              :model-value="typeof value === 'string' ? value : 'SICK'"
              @update:model-value="handleChange"
            >
              <FormControl>
                <SelectTrigger class="w-full">
                  <SelectValue />
                </SelectTrigger>
              </FormControl>
              <SelectContent>
                <SelectItem
                  v-for="option in REASONS"
                  :key="option"
                  :value="option"
                >
                  {{ reasonLabel(option) }}
                </SelectItem>
              </SelectContent>
            </Select>
          </FloatingField>
          <FloatingField
            v-slot="{ componentField }"
            name="note"
            label="Catatan"
          >
            <FormControl>
              <Textarea
                v-bind="componentField"
                maxlength="200"
                rows="3"
              />
            </FormControl>
          </FloatingField>
        </form>
      </DialogBody>
      <DialogFooter standard>
        <Button
          type="button"
          variant="outline"
          :disabled="busy"
          @click="emit('update:open', false)"
        >
          Batal
        </Button>
        <Button
          type="submit"
          :form="formId"
          :disabled="busy"
        >
          {{ busy ? 'Menyimpan…' : 'Simpan' }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
