<script setup lang="ts">
import { FormDialog } from '@mts241alikhlash/ui'
import { FormControl, toTypedSchema, useForm } from '@mts241alikhlash/ui/form'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import { computed, watch } from 'vue'
import * as z from 'zod'
import AdmissionField from '../../shared/components/AdmissionField.vue'
import type { DecisionActionKind, DecisionRowDto } from '../types'

const props = defineProps<{
  kind: DecisionActionKind | null
  row: DecisionRowDto | null
  selectedCount: number
  acting: boolean
}>()

const emit = defineEmits<{
  close: []
  confirm: [text: string]
}>()

const TITLES: Record<DecisionActionKind, string> = {
  accept: 'Terima pendaftar',
  reject: 'Tolak pendaftar',
  'accept-many': 'Terima pendaftar terpilih',
  'cancel-acceptance': 'Batalkan penerimaan',
  'cancel-rejection': 'Batalkan penolakan',
}

const reasonRequired = computed(
  () =>
    props.kind === 'reject' ||
    props.kind === 'cancel-acceptance' ||
    props.kind === 'cancel-rejection',
)

const isDestructive = computed(
  () => props.kind === 'reject' || props.kind === 'cancel-acceptance',
)

const description = computed(() => {
  if (props.kind === 'accept-many') {
    return `${props.selectedCount} pendaftar terpilih akan diterima.`
  }
  if (!props.row) return ''
  return `${props.row.applicantName} · ${props.row.registrationNumber}`
})

const schema = z
  .object({
    note: z.string().trim().max(1000, 'Catatan maksimal 1000 karakter.'),
  })
  .superRefine((data, ctx) => {
    if (reasonRequired.value && !data.note) {
      ctx.addIssue({
        code: 'custom',
        path: ['note'],
        message: 'Alasan wajib diisi.',
      })
    }
  })

const { handleSubmit, resetForm } = useForm({
  validationSchema: toTypedSchema(schema),
  initialValues: { note: '' },
})

watch(
  () => [props.kind, props.row],
  () => {
    resetForm({ values: { note: '' } })
  },
)

const onSubmit = handleSubmit((parsed) => {
  emit('confirm', parsed.note)
})
</script>

<template>
  <FormDialog
    :open="Boolean(kind)"
    :title="kind ? TITLES[kind] : ''"
    :description="description"
    submit-label="Konfirmasi"
    submitting-label="Memproses..."
    :submitting="acting"
    :destructive="isDestructive"
    data-test="decision-form"
    @update:open="(open) => !open && emit('close')"
    @submit="onSubmit"
  >
    <AdmissionField
      v-slot="{ componentField }"
      name="note"
      :label="reasonRequired ? 'Alasan' : 'Catatan (opsional)'"
      :required="reasonRequired"
    >
      <FormControl>
        <Textarea
          v-bind="componentField"
          rows="3"
          maxlength="1000"
          :disabled="acting"
        />
      </FormControl>
    </AdmissionField>
  </FormDialog>
</template>
