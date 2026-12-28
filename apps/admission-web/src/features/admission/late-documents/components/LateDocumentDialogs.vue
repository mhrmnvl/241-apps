<script setup lang="ts">
import FilePreviewDialog from '../../shared/components/FilePreviewDialog.vue'
import type { PreviewableFile } from '../../shared/types'
import type { LateDocumentRowDto } from '../types'
import LateDocumentDecisionDialog from './LateDocumentDecisionDialog.vue'
import LateDocumentUploadDialog from './LateDocumentUploadDialog.vue'

defineProps<{
  uploadRow: LateDocumentRowDto | null
  decideRow: LateDocumentRowDto | null
  acting: boolean
  previewOpen: boolean
  previewFile: PreviewableFile | null
}>()

const emit = defineEmits<{
  closeUpload: []
  upload: [file: File]
  closeDecide: []
  approve: []
  reject: [note: string]
  openFile: []
  'update:previewOpen': [value: boolean]
}>()
</script>

<template>
  <LateDocumentUploadDialog
    :row="uploadRow"
    :saving="acting"
    @close="emit('closeUpload')"
    @upload="emit('upload', $event)"
  />

  <LateDocumentDecisionDialog
    :row="decideRow"
    :saving="acting"
    @close="emit('closeDecide')"
    @approve="emit('approve')"
    @reject="emit('reject', $event)"
    @open-file="emit('openFile')"
  />

  <FilePreviewDialog
    :open="previewOpen"
    :file="previewFile"
    @update:open="emit('update:previewOpen', $event)"
  />
</template>
