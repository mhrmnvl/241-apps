<script setup lang="ts">
import { FormDialog } from '@mts241alikhlash/ui'
import { watch } from 'vue'
import { FloatingField, FormControl, useForm } from '@mts241alikhlash/ui/form'
import { Textarea } from '@mts241alikhlash/ui/textarea'
import { voidLetterSchema } from '../schemas/letterSchema'

const props = defineProps<{
  open: boolean
  submitting?: boolean
  errorMessage?: string | null
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
  submit: [voidReason: string]
}>()

const { handleSubmit, resetForm } = useForm({
  validationSchema: voidLetterSchema,
  initialValues: { voidReason: '' },
})

watch(
  () => props.open,
  (isOpen) => {
    if (isOpen) resetForm({ values: { voidReason: '' } })
  },
)

const onSubmit = handleSubmit((form) => {
  emit('submit', form.voidReason.trim())
})
</script>

<template>
  <FormDialog
    :open="open"
    title="Batalkan Surat (Void)"
    description="Surat yang dibatalkan tetap tersimpan dengan nomor aslinya sebagai riwayat audit dan tidak dapat diterbitkan ulang."
    submit-label="Batalkan Surat"
    submitting-label="Membatalkan..."
    cancel-label="Tutup"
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
          rows="3"
          maxlength="300"
          placeholder="Contoh: Jadwal pertemuan orang tua dijadwalkan ulang"
          :disabled="submitting"
        />
      </FormControl>
    </FloatingField>
  </FormDialog>
</template>
