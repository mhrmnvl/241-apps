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
import {
  examEventService,
  type SeatedStudent,
} from '../services/examEventService'

const props = defineProps<{
  roomId: string
  target: SeatedStudent | null
}>()

const emit = defineEmits<{
  close: []
  saved: []
}>()

const saving = ref(false)
const error = ref<string | null>(null)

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
  () => props.target,
  (target) => {
    if (!target) return
    resetForm({ values: { reason: '' } })
    error.value = null
  },
)

const submit = handleSubmit(async (values) => {
  const row = props.target
  if (!row || saving.value) return
  saving.value = true
  error.value = null
  const result = await examEventService.allowLate(
    props.roomId,
    row.studentId,
    values.reason,
  )
  saving.value = false
  if (result.success) {
    emit('saved')
    emit('close')
  } else {
    error.value = result.error
  }
})
</script>

<template>
  <FormDialog
    :open="target !== null"
    title="Izinkan Masuk Terlambat"
    :description="`${target?.name ?? 'Siswa'} · ${target?.classroomName ?? '-'}`"
    submit-label="Izinkan"
    submitting-label="Menyimpan..."
    :submitting="saving"
    :error-message="error"
    @update:open="(value: boolean) => !value && emit('close')"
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
