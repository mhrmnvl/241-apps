<script setup lang="ts">
import { FormDialog } from '@mts241alikhlash/ui'
import { computed, ref, watch } from 'vue'
import * as z from 'zod'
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
  <FormDialog
    :open="open"
    title="Catat Ketidakhadiran"
    :description="`${studentName}. Alasan ini mengalir ke kandidat ujian susulan.`"
    submit-label="Simpan"
    submitting-label="Menyimpan..."
    :submitting="busy"
    :error-message="error"
    @update:open="emit('update:open', $event)"
    @submit="submit"
  >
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
  </FormDialog>
</template>
