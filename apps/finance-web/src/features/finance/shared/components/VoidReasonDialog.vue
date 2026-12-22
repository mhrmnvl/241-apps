<script setup lang="ts">
import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { watch } from 'vue'
import { DatePicker, FormDialog } from '@mts241alikhlash/ui'
import { FloatingField, FormControl, useForm } from '@mts241alikhlash/ui/form'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import { voidReasonSchema } from '../schemas/voidSchema'

const props = defineProps<{
  open: boolean
  title: string
  confirmLabel?: string
  documentNumber?: string | null
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: { voidReason: string; reversalDate?: string }]
}>()

const { handleSubmit, resetForm } = useForm({
  validationSchema: voidReasonSchema,
  initialValues: {
    voidReason: '',
    reversalDate: '',
  },
})

watch(
  () => props.open,
  (isOpen) => {
    if (!isOpen) return
    resetForm({
      values: {
        voidReason: '',
        reversalDate: '',
      },
    })
  },
  { immediate: true },
)

const onSubmit = handleSubmit((form) => {
  const reversalDate = form.reversalDate?.trim()
  emit('submit', {
    voidReason: form.voidReason.trim(),
    ...(reversalDate ? { reversalDate } : {}),
  })
})
</script>

<template>
  <FormDialog
    :open="open"
    :title="`${title}${documentNumber ? ` (${documentNumber})` : ''}`"
    description="Masukkan alasan pembatalan untuk membuat jurnal pembalik otomatis."
    data-testid="void-reason-dialog"
    :submit-label="confirmLabel ?? 'Batalkan Transaksi'"
    submitting-label="Membatalkan..."
    submit-test-id="confirm-void-button"
    :submitting="submitting"
    :error-message="errorMessage"
    destructive
    @update:open="emit('update:open', $event)"
    @submit="onSubmit"
  >
    <FloatingField
      v-slot="{ componentField }"
      name="voidReason"
      label="Alasan Pembatalan"
      required
    >
      <FormControl>
        <Textarea
          v-bind="componentField"
          name="voidReason"
          rows="3"
          :disabled="submitting"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ value, handleChange }"
      name="reversalDate"
      label="Tanggal Pembalikan (Opsional)"
      always-float
    >
      <FormControl>
        <DatePicker
          :model-value="typeof value === 'string' ? value : ''"
          :placeholder="todayWib()"
          allow-future-dates
          :disabled="submitting"
          @update:model-value="handleChange"
        />
      </FormControl>
    </FloatingField>
  </FormDialog>
</template>
