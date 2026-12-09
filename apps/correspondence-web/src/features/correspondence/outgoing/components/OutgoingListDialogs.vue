<script setup lang="ts">
import CorrespondenceFilterDialog from '@/shared/components/CorrespondenceFilterDialog.vue'
import type { useOutgoingLetters } from '../composables/useOutgoingLetters'
import type { useOutgoingListDialogs } from '../composables/useOutgoingListDialogs'
import ExternalUploadDialog from './ExternalUploadDialog.vue'
import OutgoingFilterControls from './OutgoingFilterControls.vue'
import ReserveNumberDialog from './ReserveNumberDialog.vue'
import UploadScanDialog from './UploadScanDialog.vue'
import VoidLetterDialog from './VoidLetterDialog.vue'

defineProps<{
  list: ReturnType<typeof useOutgoingLetters>
  dialogs: ReturnType<typeof useOutgoingListDialogs>
}>()
</script>

<template>
  <CorrespondenceFilterDialog
    :open="dialogs.filterOpen.value"
    title="Filter Surat Keluar"
    description="Saring daftar surat keluar berdasarkan tahun, kategori, dan status."
    @update:open="dialogs.setFilterOpen"
    @reset="list.resetFilters"
  >
    <OutgoingFilterControls
      :year-filter="list.yearFilter.value"
      :year-options="list.yearOptions.value"
      :category-filter="list.categoryFilter.value"
      :categories="list.categories.value"
      :status-filter="list.statusFilter.value"
      @update:year-filter="list.setYearFilter"
      @update:category-filter="list.setCategoryFilter"
      @update:status-filter="list.setStatusFilter"
    />
  </CorrespondenceFilterDialog>

  <ReserveNumberDialog
    :open="dialogs.reserveDialogOpen.value"
    :categories="list.categories.value"
    :default-city="list.setting.value?.defaultCity ?? 'Bandung'"
    :submitting="list.reserveMutation.isPending.value"
    :error-message="dialogs.reserveError.value"
    :reserved-letter="dialogs.reservedLetter.value"
    @update:open="dialogs.setReserveDialogOpen"
    @submit="dialogs.handleReserveSubmit"
    @open-editor="dialogs.handleOpenReservedEditor"
  />

  <ExternalUploadDialog
    :open="dialogs.externalDialogOpen.value"
    :categories="list.categories.value"
    :default-city="list.setting.value?.defaultCity ?? 'Bandung'"
    :submitting="list.createExternalMutation.isPending.value"
    :error-message="dialogs.externalError.value"
    @update:open="dialogs.setExternalDialogOpen"
    @submit="dialogs.handleExternalSubmit"
  />

  <UploadScanDialog
    :open="dialogs.uploadScanOpen.value"
    :letter="dialogs.uploadScanLetter.value"
    :submitting="list.uploadArchiveMutation.isPending.value"
    :error-message="dialogs.uploadScanError.value"
    @update:open="dialogs.setUploadScanOpen"
    @submit="dialogs.handleUploadScanSubmit"
  />

  <VoidLetterDialog
    :open="dialogs.voidDialogOpen.value"
    :letter="dialogs.voidTargetLetter.value"
    :submitting="list.voidMutation.isPending.value"
    :error-message="dialogs.voidError.value"
    @update:open="dialogs.setVoidDialogOpen"
    @submit="dialogs.handleVoidSubmit"
  />
</template>
