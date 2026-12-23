<script setup lang="ts">
import { FormDialog } from '@mts241alikhlash/ui'
import { watch } from 'vue'
import { FloatingField, FormControl, useForm } from '@mts241alikhlash/ui/form'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import { rejectTransactionSchema } from '../schemas/transactionSchema'

const props = defineProps<{
  open: boolean
  documentNumber?: string | null
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [rejectionReason: string]
}>()

const { handleSubmit, resetForm } = useForm({
  validationSchema: rejectTransactionSchema,
  initialValues: {
    rejectionReason: '',
  },
})

watch(
  () => props.open,
  (isOpen) => {
    if (!isOpen) return
    resetForm({ values: { rejectionReason: '' } })
  },
  { immediate: true },
)

const onSubmit = handleSubmit((form) => {
  emit('submit', form.rejectionReason.trim())
})
</script>

<template>
  <FormDialog
    :open="open"
    :title="`Tolak Pengajuan ${documentNumber ?? ''}`"
    description="Masukkan alasan penolakan agar pembuat pengajuan dapat memperbaikinya."
    data-testid="reject-transaction-dialog"
    submit-label="Tolak Pengajuan"
    submitting-label="Menolak..."
    submit-test-id="confirm-reject-button"
    :submitting="submitting"
    :error-message="errorMessage"
    destructive
    @update:open="emit('update:open', $event)"
    @submit="onSubmit"
  >
    <FloatingField
      v-slot="{ componentField }"
      name="rejectionReason"
      label="Alasan Penolakan"
      required
    >
      <FormControl>
        <Textarea
          v-bind="componentField"
          name="rejectionReason"
          rows="3"
          :disabled="submitting"
        />
      </FormControl>
    </FloatingField>
  </FormDialog>
</template>
