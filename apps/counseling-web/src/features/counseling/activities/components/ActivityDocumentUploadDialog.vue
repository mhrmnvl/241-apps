<script setup lang="ts">
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { ref, watch } from 'vue'
import { FileDropzone } from '@mts241alikhlash/ui'
import { Alert, AlertDescription } from '@mts241alikhlash/ui/alert'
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
import { useForm } from '@mts241alikhlash/ui/form'
import { activityDocumentUploadSchema } from '../schemas/activitySchema'
import type {
  ActivityDocType,
  ActivityDocument,
  UploadActivityDocumentInput,
} from '../types'
import ActivityDocumentUploadFields from './ActivityDocumentUploadFields.vue'

const props = defineProps<{
  open: boolean
  uploading?: boolean
  nextSortOrder: number
  uploadDocument: (
    input: UploadActivityDocumentInput,
  ) => Promise<ActivityDocument>
}>()

const emit = defineEmits<{
  'update:open': [value: boolean]
}>()

const selectedFile = ref<File | null>(null)
const errorMessage = ref<string | null>(null)

const { handleSubmit, resetForm } = useForm({
  validationSchema: activityDocumentUploadSchema,
  initialValues: {
    docType: 'PROPOSAL' as ActivityDocType,
    title: '',
    notes: '',
  },
})

watch(
  () => props.open,
  (isOpen) => {
    if (isOpen) {
      errorMessage.value = null
    }
  },
)

function onFileChange(event: Event) {
  const target = event.target
  if (!(target instanceof HTMLInputElement)) return
  selectedFile.value = target.files?.[0] ?? null
}

const onSubmit = handleSubmit(async (form) => {
  if (!selectedFile.value || props.uploading) return
  errorMessage.value = null
  try {
    await props.uploadDocument({
      file: selectedFile.value,
      docType: form.docType,
      title: form.title.trim(),
      notes: form.notes.trim() || undefined,
      sortOrder: props.nextSortOrder,
    })
    selectedFile.value = null
    resetForm({
      values: {
        docType: 'PROPOSAL',
        title: '',
        notes: '',
      },
    })
    emit('update:open', false)
  } catch (err: unknown) {
    errorMessage.value = readServiceError(
      err,
      'Gagal mengunggah dokumen arsip kegiatan.',
    )
  }
})
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent size="xl">
      <DialogHeader standard>
        <DialogTitle>Unggah Dokumen Kegiatan</DialogTitle>
        <DialogDescription>
          Arsipkan proposal, susunan acara, daftar hadir, RAB, LPJ, atau
          dokumentasi foto kegiatan.
        </DialogDescription>
      </DialogHeader>

      <form
        class="flex min-h-0 flex-1 flex-col"
        @submit.prevent="onSubmit"
      >
        <DialogBody class="space-y-4">
          <Alert
            v-if="errorMessage"
            variant="destructive"
            role="alert"
          >
            <AlertDescription>{{ errorMessage }}</AlertDescription>
          </Alert>

          <FileDropzone
            accept=".pdf,.docx,.xlsx,.jpg,.jpeg,.png,.webp"
            hint="Format PDF, DOCX, XLSX, JPG, PNG, atau WebP maksimal 10 MB"
            :file-name="selectedFile?.name ?? null"
            clearable
            :disabled="uploading"
            aria-label="Unggah dokumen kegiatan"
            @change="onFileChange"
            @clear="selectedFile = null"
          />

          <ActivityDocumentUploadFields :disabled="uploading" />
        </DialogBody>

        <DialogFooter
          standard
          class="justify-between"
        >
          <Button
            type="button"
            variant="outline"
            :disabled="uploading"
            @click="emit('update:open', false)"
          >
            Batal
          </Button>
          <Button
            type="submit"
            :disabled="!selectedFile || uploading"
          >
            {{ uploading ? 'Mengunggah...' : 'Unggah Dokumen' }}
          </Button>
        </DialogFooter>
      </form>
    </DialogContent>
  </Dialog>
</template>
