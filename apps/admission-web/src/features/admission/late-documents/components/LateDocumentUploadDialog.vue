<script setup lang="ts">
import { FileDropzone } from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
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
  <Dialog
    :open="Boolean(row)"
    @update:open="(open) => !open && emit('close')"
  >
    <DialogContent size="md">
      <DialogHeader standard>
        <DialogTitle>Unggah {{ row?.documentTypeName }}</DialogTitle>
        <DialogDescription>
          {{ row?.applicantName }} · {{ row?.registrationNumber }}
        </DialogDescription>
      </DialogHeader>
      <form
        data-test="upload-form"
        class="flex min-h-0 flex-1 flex-col"
        novalidate
        @submit.prevent="onSubmit"
      >
        <DialogBody class="space-y-2">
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
        </DialogBody>
        <DialogFooter
          standard
          class="justify-between"
        >
          <Button
            type="button"
            variant="outline"
            :disabled="saving"
            @click="emit('close')"
          >
            Batal
          </Button>
          <Button
            type="submit"
            :disabled="saving"
          >
            {{ saving ? 'Mengunggah…' : 'Unggah' }}
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>
</template>
