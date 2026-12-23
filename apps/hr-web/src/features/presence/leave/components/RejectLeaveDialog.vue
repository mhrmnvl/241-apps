<script setup lang="ts">
import { FormDialog } from '@mts241alikhlash/ui'
import { watch } from 'vue'
import { FloatingField, FormControl, useForm } from '@mts241alikhlash/ui/form'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import { rejectLeaveTypedSchema } from '../schemas/leaveSchemas'

const props = defineProps<{
  open: boolean
  requestId: string
  isSaving: boolean
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  confirm: [payload: { id: string; reason: string }]
}>()

const { handleSubmit, resetForm } = useForm({
  validationSchema: rejectLeaveTypedSchema,
  initialValues: { reason: '' },
})

watch(
  () => props.open,
  (isOpen) => {
    if (isOpen) resetForm({ values: { reason: '' } })
  },
)

const onSubmit = handleSubmit((values) => {
  if (!props.requestId) return
  emit('confirm', { id: props.requestId, reason: values.reason })
})
</script>

<template>
  <FormDialog
    :open="open"
    title="Tolak Pengajuan Izin / Cuti"
    description="Tuliskan alasan penolakan yang jelas untuk pemohon."
    submit-label="Tolak Pengajuan"
    :submitting="isSaving"
    destructive
    @update:open="emit('update:open', $event)"
    @submit="onSubmit"
  >
    <FloatingField
      v-slot="{ componentField }"
      name="reason"
      label="Alasan Penolakan"
      required
    >
      <FormControl>
        <Textarea
          v-bind="componentField"
          rows="3"
          placeholder="Tuliskan alasan penolakan pengajuan..."
          :disabled="isSaving"
        />
      </FormControl>
    </FloatingField>
  </FormDialog>
</template>
