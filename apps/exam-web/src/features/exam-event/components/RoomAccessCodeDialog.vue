<script setup lang="ts">
import { FormDialog } from '@mts241alikhlash/ui'
import { ref, watch } from 'vue'
import * as z from 'zod'
import {
  FloatingField,
  FormControl,
  toTypedSchema,
  useForm,
} from '@mts241alikhlash/ui/form'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import { examEventService } from '../services/examEventService'
import type { RoomAccessCode } from '../types'

const props = defineProps<{
  open: boolean
  roomId: string
  roomName: string
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  rotated: [code: RoomAccessCode]
}>()

const error = ref<string | null>(null)
const busy = ref(false)

const schema = toTypedSchema(
  z.object({
    reason: z
      .string()
      .trim()
      .min(5, 'Alasan minimal 5 karakter')
      .max(300, 'Alasan maksimal 300 karakter'),
  }),
)

const { handleSubmit, resetForm } = useForm({
  validationSchema: schema,
  initialValues: { reason: '' },
})

watch(
  () => props.open,
  (open) => {
    if (!open) return
    resetForm({ values: { reason: '' } })
    error.value = null
  },
)

const submit = handleSubmit(async (values) => {
  if (busy.value) return
  busy.value = true
  error.value = null
  const result = await examEventService.rotateToken(props.roomId, values.reason)
  busy.value = false
  if (result.success) {
    resetForm({ values: { reason: '' } })
    emit('rotated', result.data)
    emit('update:open', false)
  } else {
    error.value = result.error
  }
})
</script>

<template>
  <FormDialog
    :open="open"
    title="Putar Token Ruangan"
    :description="`${roomName} · Token lama langsung tidak berlaku.`"
    submit-label="Putar Token"
    submitting-label="Memutar..."
    :submitting="busy"
    :error-message="error"
    @update:open="emit('update:open', $event)"
    @submit="submit"
  >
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
