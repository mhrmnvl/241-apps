<script setup lang="ts">
import { FormDialog } from '@mts241alikhlash/ui'
import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import { watch } from 'vue'
import { useForm } from '@mts241alikhlash/ui/form'
import { FloatingField, FormControl } from '@mts241alikhlash/ui/form'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import { waiveFineSchema } from '../schemas/waiveFineSchema'
import type { LoanFine, WaiveFineInput } from '../types'

const props = defineProps<{
  open: boolean
  fine: LoanFine | null
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: { id: string; data: WaiveFineInput }]
}>()

const { handleSubmit, resetForm } = useForm({
  validationSchema: waiveFineSchema,
  initialValues: { reason: '' },
})

watch(
  () => props.open,
  (isOpen) => {
    if (!isOpen) return
    resetForm({ values: { reason: '' } })
  },
)

const onSubmit = handleSubmit((form) => {
  if (!props.fine) return
  emit('submit', { id: props.fine.id, data: { reason: form.reason.trim() } })
})
</script>

<template>
  <FormDialog
    :open="open"
    :title="`Bebaskan Denda ${fine ? formatRupiah(fine.amountRupiah) : ''}`"
    description="Cantumkan alasan pembebasan atau dispensasi denda perpustakaan."
    submit-label="Bebaskan"
    submitting-label="Memproses..."
    :submitting="submitting"
    :error-message="errorMessage"
    @update:open="emit('update:open', $event)"
    @submit="onSubmit"
  >
    <FloatingField
      v-slot="{ componentField }"
      name="reason"
      label="Alasan Pembebasan"
      required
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
