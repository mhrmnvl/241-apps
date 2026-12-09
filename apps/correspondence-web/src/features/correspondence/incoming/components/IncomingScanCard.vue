<script setup lang="ts">
import { FileDropzone } from '@mts241alikhlash/ui'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import ScanPreviewBox from '@/shared/components/ScanPreviewBox.vue'
import type { IncomingLetter } from '../types'

defineProps<{
  letter: IncomingLetter
  scanUrl: string | null
  scanLoading: boolean
  scanError: boolean
  canUpdate: boolean
  uploading: boolean
}>()

const emit = defineEmits<{
  reload: []
  download: []
  upload: [event: Event]
}>()
</script>

<template>
  <Card
    gap="none"
    class="shadow-none"
    data-testid="incoming-scan-card"
  >
    <CardHeader standard>
      <CardTitle size="md">Berkas Scan Surat</CardTitle>
    </CardHeader>

    <CardContent
      variant="standard"
      class="space-y-3"
    >
      <ScanPreviewBox
        :has-file="Boolean(letter.fileStorageKey)"
        :object-url="scanUrl"
        :mime-type="letter.fileMimeType"
        :file-name="letter.fileOriginalName"
        :file-size-bytes="letter.fileSizeBytes"
        :loading="scanLoading"
        :error="scanError"
        show-header
        empty-description="Unggah salinan PDF atau gambar surat masuk sebagai arsip digital."
        error-description="Pratinjau scan surat masuk tidak dapat dimuat."
        image-test-id="incoming-scan-image"
        pdf-test-id="incoming-scan-pdf"
        download-test-id="download-incoming-file-button"
        @reload="emit('reload')"
        @download="emit('download')"
      />

      <FileDropzone
        v-if="canUpdate"
        accept=".pdf,.png,.jpg,.jpeg,.webp"
        aria-label="Unggah atau ganti berkas scan surat masuk"
        :placeholder="
          letter.fileStorageKey
            ? 'Klik atau tarik berkas untuk mengganti scan'
            : 'Klik atau tarik PDF/gambar scan ke sini'
        "
        hint="PDF, PNG, JPG, atau WebP (maks 5 MB)"
        :disabled="uploading"
        @change="emit('upload', $event)"
      />
    </CardContent>
  </Card>
</template>
