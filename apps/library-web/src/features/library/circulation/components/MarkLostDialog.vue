<script setup lang="ts">
import { watch } from 'vue'
import { useForm } from '@mts241alikhlash/ui/form'
import { FormDialog, FormattedNumberInput } from '@mts241alikhlash/ui'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import { markLostSchema } from '../schemas/circulationSchemas'
import type { BookLoan, MarkLostInput } from '../types'

const props = defineProps<{
  open: boolean
  loan: BookLoan | null
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: { id: string; data: MarkLostInput }]
}>()

const { handleSubmit, resetForm } = useForm({
  validationSchema: markLostSchema,
  initialValues: {
    replacementAmountRupiah: 0,
    notes: '',
  },
})

watch(
  () => props.open,
  (isOpen) => {
    if (!isOpen) return
    resetForm({ values: { replacementAmountRupiah: 0, notes: '' } })
  },
)

const onSubmit = handleSubmit((form) => {
  if (!props.loan) return
  emit('submit', {
    id: props.loan.id,
    data: {
      replacementAmountRupiah:
        form.replacementAmountRupiah > 0 ? form.replacementAmountRupiah : null,
      notes: form.notes.trim() || null,
    },
  })
})
</script>

<template>
  <FormDialog
    :open="open"
    :title="`Tandai Hilang ${loan?.copyCode ?? ''}`"
    description="Eksemplar akan berstatus dihapusbukukan dan denda penggantian dapat dicatat."
    submit-label="Tandai Hilang"
    submitting-label="Memproses..."
    :submitting="submitting"
    :error-message="errorMessage"
    destructive
    @update:open="emit('update:open', $event)"
    @submit="onSubmit"
  >
    <FloatingField
      v-slot="{ value, handleChange }"
      name="replacementAmountRupiah"
      label="Biaya Ganti Rugi"
      always-float
    >
      <FormControl>
        <FormattedNumberInput
          :model-value="value"
          numeric
          thousands
          prefix="Rp"
          :disabled="submitting"
          @update:model-value="handleChange"
        />
      </FormControl>
    </FloatingField>

    <FloatingField
      v-slot="{ componentField }"
      name="notes"
      label="Keterangan"
    >
      <FormControl>
        <Textarea
          v-bind="componentField"
          rows="3"
          :disabled="submitting"
        />
      </FormControl>
    </FloatingField>
  </FormDialog>
</template>
