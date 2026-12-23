<script setup lang="ts">
import { FormDialog } from '@mts241alikhlash/ui'
import { formatMonthYear } from '@mts241alikhlash/web-shared/utils/format'
import { watch } from 'vue'
import { FloatingField, FormControl, useForm } from '@mts241alikhlash/ui/form'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import { reopenPeriodSchema } from '../schemas/periodSchema'

const props = defineProps<{
  open: boolean
  period: { year: number; month: number } | null
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: { year: number; month: number; reopenReason: string }]
}>()

const { handleSubmit, resetForm } = useForm({
  validationSchema: reopenPeriodSchema,
  initialValues: {
    reopenReason: '',
  },
})

watch(
  () => props.open,
  (isOpen) => {
    if (!isOpen) return
    resetForm({ values: { reopenReason: '' } })
  },
  { immediate: true },
)

const onSubmit = handleSubmit((form) => {
  if (!props.period) return
  emit('submit', {
    year: props.period.year,
    month: props.period.month,
    reopenReason: form.reopenReason.trim(),
  })
})
</script>

<template>
  <FormDialog
    :open="open"
    :title="`Buka Kembali Periode ${period ? formatMonthYear(period.year, period.month) : ''}`"
    description="Masukkan alasan pembukaan kembali periode fiskal untuk pencatatan audit."
    data-testid="reopen-period-dialog"
    submit-label="Buka Kembali"
    submitting-label="Memproses..."
    :submitting="submitting"
    :error-message="errorMessage"
    @update:open="emit('update:open', $event)"
    @open-auto-focus.prevent
    @submit="onSubmit"
  >
    <FloatingField
      v-slot="{ componentField }"
      name="reopenReason"
      label="Alasan Buka Kembali"
      required
    >
      <FormControl>
        <Textarea
          v-bind="componentField"
          name="reopenReason"
          rows="3"
          :disabled="submitting"
        />
      </FormControl>
    </FloatingField>
  </FormDialog>
</template>
