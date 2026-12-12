<script setup lang="ts">
import type { AdmissionGradeDto, AdmissionType } from '../../shared/types'
import type {
  EnrollmentRowDto,
  EnrollmentYearDto,
  NisPreviewDto,
} from '../types'
import EnrollmentProcessDialog from './EnrollmentProcessDialog.vue'
import NisLockDialog from './NisLockDialog.vue'
import NisManageDialog from './NisManageDialog.vue'
import NisPreviewDialog from './NisPreviewDialog.vue'
import PlacementEditDialog from './PlacementEditDialog.vue'

defineProps<{
  processOpen: boolean
  selectedCount: number
  nisnError: string
  placementRow: EnrollmentRowDto | null
  grades: AdmissionGradeDto[]
  placementYearLocked: boolean
  nisManageOpen: boolean
  years: EnrollmentYearDto[]
  currentYear: EnrollmentYearDto | null
  doneCount: number
  syncPending: number
  nisOpen: boolean
  nisLoading: boolean
  nisError: string
  nisPreview: NisPreviewDto | null
  lockOpen: boolean
  acting: boolean
}>()

const yearId = defineModel<string>('yearId', { required: true })

const emit = defineEmits<{
  closeProcess: []
  confirmProcess: []
  closePlacement: []
  savePlacement: [
    payload: { admissionType: AdmissionType; targetGradeId: string },
  ]
  closeNisManage: []
  openPreview: []
  openLock: []
  retrySync: []
  closeNis: []
  confirmNis: []
  closeLock: []
  confirmLock: []
}>()
</script>

<template>
  <EnrollmentProcessDialog
    :open="processOpen"
    :selected-count="selectedCount"
    :nisn-error="nisnError"
    :acting="acting"
    @close="emit('closeProcess')"
    @confirm="emit('confirmProcess')"
  />

  <PlacementEditDialog
    :row="placementRow"
    :grades="grades"
    :year-locked="placementYearLocked"
    :acting="acting"
    @close="emit('closePlacement')"
    @save="emit('savePlacement', $event)"
  />

  <NisManageDialog
    v-model:year-id="yearId"
    :open="nisManageOpen"
    :years="years"
    :current-year="currentYear"
    :done-count="doneCount"
    :sync-pending="syncPending"
    :acting="acting"
    @close="emit('closeNisManage')"
    @open-preview="emit('openPreview')"
    @open-lock="emit('openLock')"
    @retry-sync="emit('retrySync')"
  />

  <NisPreviewDialog
    :open="nisOpen"
    :loading="nisLoading"
    :error="nisError"
    :preview="nisPreview"
    :acting="acting"
    @close="emit('closeNis')"
    @confirm="emit('confirmNis')"
  />

  <NisLockDialog
    :open="lockOpen"
    :acting="acting"
    @close="emit('closeLock')"
    @confirm="emit('confirmLock')"
  />
</template>
