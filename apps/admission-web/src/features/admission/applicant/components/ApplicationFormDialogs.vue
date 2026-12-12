<script setup lang="ts">
import {
  Dialog,
  DialogBody,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from '@mts241alikhlash/ui/dialog'
import FilePreviewDialog from '../../shared/components/FilePreviewDialog.vue'
import type { PreviewableFile } from '../../shared/types'
import type { FormApplicationRecord } from '../types'
import ApplicationIntro from './ApplicationIntro.vue'

defineProps<{
  application: FormApplicationRecord
  academicYearName: string | null
  showIntro: boolean
  introRequiresAgreement: boolean
  previewOpen: boolean
  previewFile: PreviewableFile | null
}>()

const emit = defineEmits<{
  closeIntro: []
  continueIntro: []
  'update:previewOpen': [value: boolean]
}>()
</script>

<template>
  <FilePreviewDialog
    :open="previewOpen"
    :file="previewFile"
    @update:open="emit('update:previewOpen', $event)"
  />

  <Dialog
    :open="showIntro"
    @update:open="!$event && emit('closeIntro')"
  >
    <DialogContent
      size="xl"
      class="max-h-[90dvh]"
    >
      <DialogHeader standard>
        <DialogTitle>Ketentuan Pendaftaran</DialogTitle>
        <DialogDescription>
          Informasi gelombang dan ketentuan pendaftaran.
        </DialogDescription>
      </DialogHeader>
      <DialogBody>
        <ApplicationIntro
          :application="application"
          :academic-year-name="academicYearName"
          :requires-agreement="introRequiresAgreement"
          @start="emit('continueIntro')"
        />
      </DialogBody>
    </DialogContent>
  </Dialog>
</template>
