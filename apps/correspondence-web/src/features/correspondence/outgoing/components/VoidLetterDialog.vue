<script setup lang="ts">
import { FormDialog } from '@mts241alikhlash/ui'
import { watch } from 'vue'
import { AlertTriangle } from '@lucide/vue'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { FloatingField, FormControl, useForm } from '@mts241alikhlash/ui/form'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import { voidLetterSchema } from '../schemas/outgoingSchemas'
import type { OutgoingLetter } from '../types'

const props = defineProps<{
  open: boolean
  letter: OutgoingLetter | null
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [payload: { id: string; voidReason: string }]
}>()

const { handleSubmit, resetForm } = useForm({
  validationSchema: voidLetterSchema,
  initialValues: {
    voidReason: '',
  },
})

watch(
  () => [props.open, props.letter] as const,
  ([isOpen]) => {
    if (!isOpen) return
    resetForm({ values: { voidReason: '' } })
  },
  { immediate: true },
)

const onSubmit = handleSubmit((form) => {
  if (!props.letter) return
  emit('submit', {
    id: props.letter.id,
    voidReason: form.voidReason.trim(),
  })
})
</script>

<template>
  <FormDialog
    :open="open"
    title="Batalkan Surat Keluar (Void)"
    description="Surat yang dibatalkan akan menandai nomor sebagai tidak terpakai dan tidak dapat diubah kembali."
    data-testid="void-letter-dialog"
    submit-label="Batalkan Surat"
    submitting-label="Membatalkan..."
    :submitting="submitting"
    :error-message="errorMessage"
    destructive
    @update:open="emit('update:open', $event)"
    @submit="onSubmit"
  >
    <Alert class="border-warning/30 bg-warning/10 text-warning">
      <AlertTriangle class="size-4" />
      <AlertTitle>Nomor tidak digunakan ulang</AlertTitle>
      <AlertDescription>
        Nomor surat
        <span class="font-semibold tabular-nums">
          {{ letter?.letterNumber || '-' }}
        </span>
        tetap tercatat pada log penomoran sebagai dibatalkan.
      </AlertDescription>
    </Alert>

    <FloatingField
      v-slot="{ componentField }"
      name="voidReason"
      label="Alasan Pembatalan"
      required
      always-float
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
