<script setup lang="ts">
import { FileDropzone, FormDialog } from '@mts241alikhlash/ui'
import { toTypedSchema, useForm } from '@mts241alikhlash/ui/form'
import { watch } from 'vue'
import * as z from 'zod'
import { MAX_DOCUMENT_BYTES } from '@/shared/format'
import type { LateDocumentRowDto } from '../types'

const props = defineProps<{
  row: LateDocumentRowDto | null
  saving: boolean
}>()

const emit = defineEmits<{
  close: []
  upload: [file: File]
}>()

const ACCEPTED = new Set(['image/jpeg', 'image/png', 'application/pdf'])

const schema = z.object({
  file: z
    .instanceof(File, { error: 'Berkas susulan wajib dipilih.' })
    .refine(
      (f) => !f.type || ACCEPTED.has(f.type),
      'Format berkas harus JPG, PNG, atau PDF.',
    )
    .refine(
      (f) => f.size <= MAX_DOCUMENT_BYTES,
      'Ukuran berkas maksimal 10 MB.',
    ),
})

const { values, errors, handleSubmit, resetForm, setFieldValue } = useForm({
  validationSchema: toTypedSchema(schema),
  initialValues: {},
})

watch(
  () => props.row,
  () => {
    resetForm({ values: {} })
  },
)

function handlePick(event: Event): void {
  const input = event.target
  if (input instanceof HTMLInputElement) {
    setFieldValue('file', input.files?.[0])
  }
}

const onSubmit = handleSubmit((parsed) => {
  emit('upload', parsed.file)
})
</script>

<template>
  <FormDialog
    :open="Boolean(row)"
    :title="`Unggah ${row?.documentTypeName ?? ''}`"
    :description="`${row?.applicantName ?? ''} · ${row?.registrationNumber ?? ''}`"
    submit-label="Unggah"
    submitting-label="Mengunggah..."
    :submitting="saving"
    data-test="upload-form"
    @update:open="(open) => !open && emit('close')"
    @submit="onSubmit"
  >
    <FileDropzone
      :file-name="values.file?.name"
      clearable
      :disabled="saving"
      :invalid="Boolean(errors.file)"
      accept=".jpg,.jpeg,.png,.pdf"
      aria-label="Pilih berkas susulan"
      hint="JPG, PNG, atau PDF, maks. 10 MB"
      @change="handlePick"
      @clear="setFieldValue('file', undefined)"
    />
    <p
      v-if="errors.file"
      class="text-control text-destructive"
    >
      {{ errors.file }}
    </p>
  </FormDialog>
</template>
