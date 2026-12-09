<script setup lang="ts">
import { computed } from 'vue'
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
import ScanPreviewBox from '@/shared/components/ScanPreviewBox.vue'
import { hasMyDispositionAttachment } from '../composables/useMyDispositions'
import type { MyDisposition } from '../types'
import MyDispositionMetaGrid from './MyDispositionMetaGrid.vue'

const props = withDefaults(
  defineProps<{
    open: boolean
    disposition: MyDisposition | null
    canUpdateOwn: boolean
    scanUrl: string | null
    scanLoading?: boolean
    scanError?: boolean
  }>(),
  {
    scanLoading: false,
    scanError: false,
  },
)

const emit = defineEmits<{
  'update:open': [value: boolean]
  'reload-scan': []
  download: [disposition: MyDisposition]
  'update-status': [disposition: MyDisposition]
}>()

const hasAttachment = computed(() =>
  props.disposition ? hasMyDispositionAttachment(props.disposition) : false,
)
</script>

<template>
  <Dialog
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent
      size="xl"
      data-testid="my-disposition-detail-dialog"
    >
      <DialogHeader standard>
        <DialogTitle>
          {{ disposition?.incomingLetter.subject || 'Detail Disposisi' }}
        </DialogTitle>
        <DialogDescription>
          Detail disposisi surat masuk, catatan tindak lanjut, dan lampiran
          berkas scan.
        </DialogDescription>
      </DialogHeader>

      <DialogBody
        v-if="disposition"
        class="space-y-4"
      >
        <MyDispositionMetaGrid :disposition="disposition" />

        <div class="space-y-3 rounded-md border p-3">
          <p class="text-control font-medium text-foreground">
            Berkas Scan Surat Masuk
          </p>

          <ScanPreviewBox
            :has-file="hasAttachment"
            :object-url="scanUrl"
            :mime-type="disposition.incomingLetter.fileMimeType"
            :file-name="disposition.incomingLetter.fileOriginalName"
            :file-size-bytes="disposition.incomingLetter.fileSizeBytes"
            :loading="scanLoading"
            :error="scanError"
            compact
            show-header
            image-test-id="my-disposition-scan-image"
            pdf-test-id="my-disposition-scan-pdf"
            download-test-id="my-disposition-download-button"
            @reload="emit('reload-scan')"
            @download="emit('download', disposition)"
          />
        </div>
      </DialogBody>

      <DialogFooter
        standard
        :class="canUpdateOwn ? 'justify-between' : undefined"
      >
        <Button
          type="button"
          variant="outline"
          data-testid="my-disposition-detail-close-button"
          @click="emit('update:open', false)"
        >
          Tutup
        </Button>
        <Button
          v-if="canUpdateOwn && disposition"
          type="button"
          data-testid="my-disposition-detail-update-button"
          @click="emit('update-status', disposition)"
        >
          Ubah Status
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
