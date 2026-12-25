<script setup lang="ts">
import { ref, watch } from 'vue'
import * as z from 'zod'
import { FormattedNumberInput, FormDialog } from '@mts241alikhlash/ui'
import {
  FloatingField,
  FormControl,
  toTypedSchema,
  useForm,
} from '@mts241alikhlash/ui/form'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import { examEventService } from '../services/examEventService'

const props = defineProps<{
  open: boolean
  roomId: string
  roomName: string
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  extended: []
}>()

const error = ref<string | null>(null)
const busy = ref(false)

const schema = toTypedSchema(
  z.object({
    minutes: z
      .number({ error: 'Tambahan menit wajib diisi' })
      .int('Tambahan menit harus bilangan bulat')
      .min(1, 'Tambahan menit minimal 1')
      .max(120, 'Tambahan menit maksimal 120'),
    reason: z
      .string()
      .trim()
      .min(5, 'Alasan minimal 5 karakter')
      .max(300, 'Alasan maksimal 300 karakter'),
  }),
)

const { handleSubmit, resetForm } = useForm({
  validationSchema: schema,
  initialValues: { minutes: 10, reason: '' },
})

watch(
  () => props.open,
  (open) => {
    if (!open) return
    resetForm({ values: { minutes: 10, reason: '' } })
    error.value = null
  },
)

const submit = handleSubmit(async (values) => {
  if (busy.value) return
  busy.value = true
  error.value = null
  const done = await examEventService.extendRoomTime(
    props.roomId,
    values.minutes,
    values.reason,
  )
  busy.value = false
  if (done) {
    resetForm({ values: { minutes: 10, reason: '' } })
    emit('extended')
    emit('update:open', false)
  } else {
    error.value = 'Gagal menambah waktu ruangan.'
  }
})
</script>

<template>
  <FormDialog
    :open="open"
    title="Tambah Waktu Ruangan"
    :description="`${roomName} · Penambahan waktu berlaku untuk seluruh peserta aktif di ruangan ini.`"
    submit-label="Tambah Waktu"
    submitting-label="Menyimpan..."
    :submitting="busy"
    :error-message="error"
    @update:open="emit('update:open', $event)"
    @submit="submit"
  >
    <FloatingField
      v-slot="{ value, handleChange }"
      name="minutes"
      label="Tambahan Menit"
      required
    >
      <FormControl>
        <FormattedNumberInput
          :model-value="typeof value === 'number' ? value : null"
          numeric
          suffix=" menit"
          :max-digits="3"
          @update:model-value="handleChange"
        />
      </FormControl>
    </FloatingField>
    <FloatingField
      v-slot="{ componentField }"
      name="reason"
      label="Alasan"
      required
    >
      <FormControl>
        <Textarea
          v-bind="componentField"
          maxlength="300"
          rows="3"
        />
      </FormControl>
    </FloatingField>
  </FormDialog>
</template>
