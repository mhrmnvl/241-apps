<script setup lang="ts">
import { FilterDialog } from '@mts241alikhlash/ui'
import type { DocumentTypeDto } from '../../document-types/types'
import FilePreviewDialog from '../../shared/components/FilePreviewDialog.vue'
import type { PreviewableFile } from '../../shared/types'
import type { WaveDto } from '../../waves/types'
import type { LateDocumentRowDto, LateDocumentStatusFilter } from '../types'
import LateDocumentDecisionDialog from './LateDocumentDecisionDialog.vue'
import LateDocumentFilterControls from './LateDocumentFilterControls.vue'
import LateDocumentUploadDialog from './LateDocumentUploadDialog.vue'

defineProps<{
  filterOpen: boolean
  activeFilterCount: number
  lateTypes: DocumentTypeDto[]
  waves: WaveDto[]
  uploadRow: LateDocumentRowDto | null
  decideRow: LateDocumentRowDto | null
  acting: boolean
  previewOpen: boolean
  previewFile: PreviewableFile | null
}>()

const statusFilter = defineModel<LateDocumentStatusFilter>('statusFilter', {
  required: true,
})
const typeFilter = defineModel<string>('typeFilter', { required: true })
const waveFilter = defineModel<string>('waveFilter', { required: true })

const emit = defineEmits<{
  'update:filterOpen': [value: boolean]
  resetFilters: []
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
  <FilterDialog
    :open="filterOpen"
    title="Filter Berkas Susulan"
    description="Saring berkas susulan berdasarkan status, jenis berkas, dan gelombang."
    @update:open="emit('update:filterOpen', $event)"
    @reset="emit('resetFilters')"
  >
    <LateDocumentFilterControls
      v-model:status-filter="statusFilter"
      v-model:type-filter="typeFilter"
      v-model:wave-filter="waveFilter"
      :late-types="lateTypes"
      :waves="waves"
      full-width
    />
  </FilterDialog>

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
