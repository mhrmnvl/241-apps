<script setup lang="ts">
import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { watch } from 'vue'
import { DatePicker, FormDialog } from '@mts241alikhlash/ui'
import { FloatingField, FormControl, useForm } from '@mts241alikhlash/ui/form'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import { reverseJournalSchema } from '../schemas/journalSchema'

const props = defineProps<{
  open: boolean
  entryNumber?: string | null
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: { reason: string; reversalDate?: string }]
}>()

const { handleSubmit, resetForm } = useForm({
  validationSchema: reverseJournalSchema,
  initialValues: {
    reason: '',
    reversalDate: '',
  },
})

watch(
  () => props.open,
  (isOpen) => {
    if (!isOpen) return
    resetForm({
      values: {
        reason: '',
        reversalDate: '',
      },
    })
  },
  { immediate: true },
)

const onSubmit = handleSubmit((form) => {
  const reversalDate = form.reversalDate?.trim()
  emit('submit', {
    reason: form.reason.trim(),
    ...(reversalDate ? { reversalDate } : {}),
  })
})
</script>

<template>
  <FormDialog
    :open="open"
    :title="`Balik Jurnal ${entryNumber ?? ''}`"
    description="Masukkan alasan pembalikan untuk membuat jurnal pembalik otomatis."
    data-testid="reverse-journal-dialog"
    submit-label="Balik Jurnal"
    submitting-label="Membalik..."
    submit-test-id="confirm-reverse-journal"
    :submitting="submitting"
    :error-message="errorMessage"
    destructive
    @update:open="emit('update:open', $event)"
    @submit="onSubmit"
  >
    <FloatingField
      v-slot="{ componentField }"
      name="reason"
      label="Alasan Pembalikan"
      required
    >
      <FormControl>
        <Textarea
          v-bind="componentField"
          name="reason"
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
