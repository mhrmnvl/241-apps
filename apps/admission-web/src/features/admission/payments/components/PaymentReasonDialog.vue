<script setup lang="ts">
import { FormDialog } from '@mts241alikhlash/ui'
import { FormControl, toTypedSchema, useForm } from '@mts241alikhlash/ui/form'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import { watch } from 'vue'
import * as z from 'zod'
import AdmissionField from '../../shared/components/AdmissionField.vue'
import type { PaymentQueueRowDto } from '../types'

const props = defineProps<{
  kind: 'reject' | 'cancel' | null
  row: PaymentQueueRowDto | null
  acting: boolean
}>()

const emit = defineEmits<{
  close: []
  confirm: [note: string]
}>()

const schema = z.object({
  note: z
    .string()
    .trim()
    .min(1, 'Alasan wajib diisi.')
    .max(500, 'Alasan maksimal 500 karakter.'),
})

const { handleSubmit, resetForm } = useForm({
  validationSchema: toTypedSchema(schema),
  initialValues: { note: '' },
})

watch(
  () => props.kind,
  (next) => {
    if (!next) return
    resetForm({ values: { note: '' } })
  },
)

const onSubmit = handleSubmit((parsed) => {
  emit('confirm', parsed.note)
})
</script>

<template>
  <FormDialog
    v-if="kind && row"
    open
    :title="
      kind === 'reject' ? 'Tolak Pembayaran' : 'Batalkan Verifikasi Pembayaran'
    "
    :description="`${row.applicantName} · ${row.registrationNumber}`"
    submit-label="Konfirmasi"
    submitting-label="Memproses..."
    :submitting="acting"
    destructive
    @update:open="!$event && emit('close')"
    @submit="onSubmit"
  >
    <AdmissionField
      v-slot="{ componentField }"
      name="note"
      label="Alasan"
      required
    >
      <FormControl>
        <Textarea
          v-bind="componentField"
          rows="3"
          maxlength="500"
          :disabled="acting"
        />
      </FormControl>
    </AdmissionField>
  </FormDialog>
</template>
