<script setup lang="ts">
import { computed } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import {
  AlertDialog,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from '@mts241alikhlash/ui/alert-dialog'
import { Button } from '@mts241alikhlash/ui/button'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import DispositionFormDialog from '../components/DispositionFormDialog.vue'
import DispositionPanel from '../components/DispositionPanel.vue'
import DispositionStatusDialog from '../components/DispositionStatusDialog.vue'
import IncomingFormDialog from '../components/IncomingFormDialog.vue'
import IncomingMetadataCard from '../components/IncomingMetadataCard.vue'
import IncomingScanCard from '../components/IncomingScanCard.vue'
import { useIncomingDetailDialogs } from '../composables/useIncomingDetailDialogs'
import { useIncomingLetterDetail } from '../composables/useIncomingLetterDetail'
import { formatAgendaNumber } from '../schemas/incomingSchemas'

const route = useRoute()
const router = useRouter()

const letterId = computed(() =>
  typeof route.params.id === 'string' ? route.params.id : '',
)

const detail = useIncomingLetterDetail(letterId)
const dialogs = useIncomingDetailDialogs(detail, router)

useBreadcrumbs(() => {
  const current = detail.letter.value
  if (!current) return null
  const trail = route.meta.breadcrumbs ?? []
  const label = `${formatAgendaNumber(current.agendaYear, current.agendaNumber)} — ${current.subject}`
  return [...trail.slice(0, -1), { title: label }]
})

function goBack(): void {
  void router.push('/incoming')
}
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <IncomingMetadataCard
      :letter="detail.letter.value ?? null"
      :pending="detail.isPending.value"
      :error="detail.isError.value"
      :can-update="detail.canUpdateIncoming.value"
      :can-delete="detail.canDeleteIncoming.value"
      @back="goBack"
      @edit="dialogs.openEditDialog"
      @delete="dialogs.deleteConfirmOpen.value = true"
      @retry="() => void detail.refetch()"
    >
      <div
        v-if="detail.letter.value"
        class="grid gap-4 xl:grid-cols-2"
      >
        <IncomingScanCard
          :letter="detail.letter.value"
          :scan-url="detail.scanUrl.value"
          :scan-loading="detail.scanLoading.value"
          :scan-error="Boolean(detail.scanError.value)"
          :can-update="detail.canUpdateIncoming.value"
          :uploading="detail.uploadFileMutation.isPending.value"
          @reload="() => void detail.reloadScan()"
          @download="
            () =>
              detail.letter.value &&
              void detail.downloadFile(detail.letter.value)
          "
          @upload="dialogs.handleScanUpload"
        />

        <DispositionPanel
          :dispositions="detail.letter.value.dispositions"
          :can-manage="detail.canManageDispositions.value"
          :deleting-id="dialogs.deletingDispositionId.value"
          @add="dialogs.openAddDisposition"
          @edit="dialogs.openEditDisposition"
          @update-status="dialogs.openStatusDialog"
          @delete="dialogs.handleDeleteDisposition"
        />
      </div>
    </IncomingMetadataCard>

    <template v-if="detail.letter.value">
      <IncomingFormDialog
        v-model:open="dialogs.editDialogOpen.value"
        :editing="detail.letter.value"
        :submitting="dialogs.isEditSubmitting.value"
        :error-message="dialogs.editError.value"
        :can-upload-file="detail.canUpdateIncoming.value"
        @update="dialogs.handleUpdateLetter"
      />

      <DispositionFormDialog
        v-model:open="dialogs.dispositionFormOpen.value"
        :editing="dialogs.editingDisposition.value"
        :submitting="dialogs.isDispositionSubmitting.value"
        :error-message="dialogs.dispositionFormError.value"
        @create="dialogs.handleCreateDisposition"
        @update="dialogs.handleUpdateDisposition"
      />

      <DispositionStatusDialog
        v-model:open="dialogs.statusDialogOpen.value"
        :disposition="dialogs.statusTarget.value"
        :submitting="detail.updateDispositionMutation.isPending.value"
        :error-message="dialogs.statusError.value"
        @submit="dialogs.handleUpdateStatus"
      />

      <AlertDialog v-model:open="dialogs.deleteConfirmOpen.value">
        <AlertDialogContent>
          <AlertDialogHeader>
            <AlertDialogTitle>Hapus Surat Masuk?</AlertDialogTitle>
            <AlertDialogDescription>
              Surat masuk {{ detail.letter.value.subject }} beserta disposisinya
              akan dihapus dan tidak dapat dipulihkan.
            </AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <Button
              type="button"
              variant="outline"
              :disabled="detail.deleteLetterMutation.isPending.value"
              @click="dialogs.deleteConfirmOpen.value = false"
            >
              Batal
            </Button>
            <Button
              type="button"
              variant="destructive"
              :disabled="detail.deleteLetterMutation.isPending.value"
              data-testid="confirm-delete-incoming"
              @click="dialogs.confirmDeleteLetter"
            >
              {{
                detail.deleteLetterMutation.isPending.value
                  ? 'Menghapus...'
                  : 'Hapus'
              }}
            </Button>
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>
    </template>
  </div>
</template>
