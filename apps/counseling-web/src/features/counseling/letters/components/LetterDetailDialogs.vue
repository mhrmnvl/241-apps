<script setup lang="ts">
import type { LetterDetail } from '../types'
import UploadSignedScanDialog from './UploadSignedScanDialog.vue'
import VoidLetterDialog from './VoidLetterDialog.vue'

defineProps<{
  letter: LetterDetail | null
  uploadScanOpen: boolean
  voidOpen: boolean
  uploadingArchive?: boolean
  voiding?: boolean
  voidError?: string | null
  uploadSignedArchive: (file: File) => Promise<LetterDetail>
}>()

const emit = defineEmits<{
  'update:uploadScanOpen': [value: boolean]
  'update:voidOpen': [value: boolean]
  void: [voidReason: string]
}>()
</script>

<template>
  <UploadSignedScanDialog
    v-if="letter"
    :open="uploadScanOpen"
    :replacing="letter.status === 'SIGNED_ARCHIVED'"
    :uploading="uploadingArchive"
    :upload-signed-archive="uploadSignedArchive"
    @update:open="emit('update:uploadScanOpen', $event)"
  />

  <VoidLetterDialog
    :open="voidOpen"
    :submitting="voiding"
    :error-message="voidError"
    @update:open="emit('update:voidOpen', $event)"
    @submit="emit('void', $event)"
  />
</template>
