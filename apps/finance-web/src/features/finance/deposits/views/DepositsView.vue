<script setup lang="ts">
import { ref } from 'vue'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import {
  Tabs,
  TabsContent,
  TabsList,
  TabsTrigger,
} from '@mts241alikhlash/ui/tabs'
import DepositsHistoryTab from '../components/DepositsHistoryTab.vue'
import DepositSlipPrintDialog from '../components/DepositSlipPrintDialog.vue'
import EditDepositDialog from '../components/EditDepositDialog.vue'
import RejectDepositDialog from '../components/RejectDepositDialog.vue'
import UnremittedTab from '../components/UnremittedTab.vue'
import UnremittedToolbar from '../components/UnremittedToolbar.vue'
import { useDeposits } from '../composables/useDeposits'
import { useDepositWorkflow } from '../composables/useDepositWorkflow'
import { useUnremittedSelection } from '../composables/useUnremittedSelection'

const activeTab = ref<'unremitted' | 'deposits'>('unremitted')

const {
  canRead,
  canCreate,
  canApprove,
  unremittedSourceFilter,
  unremittedDateRange,
  unremittedSearch,
  unremitted,
  unremittedLoading,
  unremittedError,
  refetchUnremitted,
  depositsPage,
  depositsStatusFilter,
  depositsSearch,
  deposits,
  depositsMeta,
  depositsLoading,
  depositsError,
  refetchDeposits,
  createMutation,
  updateMutation,
  submitMutation,
  receiveMutation,
  rejectMutation,
} = useDeposits()

const selection = useUnremittedSelection({
  unremitted,
  activeTab,
  createDeposit: (body) => createMutation.mutateAsync(body),
})

const workflow = useDepositWorkflow({
  unremitted,
  updateDeposit: (payload) => updateMutation.mutateAsync(payload),
  submitDeposit: (id) => submitMutation.mutateAsync(id),
  receiveDeposit: (id) => receiveMutation.mutateAsync(id),
  rejectDeposit: (payload) => rejectMutation.mutateAsync(payload),
})
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Setor Bendahara</CardTitle>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto p-4"
      >
        <Alert
          v-if="!canRead"
          class="shrink-0"
        >
          <AlertTitle>Akses setoran kasir tidak tersedia</AlertTitle>
          <AlertDescription>
            Anda belum memiliki izin membaca daftar pembayaran loket
            (finance-payments.read).
          </AlertDescription>
        </Alert>

        <Tabs
          v-else
          v-model="activeTab"
          class="shrink-0"
        >
          <Card
            gap="none"
            class="overflow-hidden"
          >
            <div
              class="flex flex-row flex-wrap items-stretch justify-between gap-3 border-b bg-muted/30 px-4"
            >
              <TabsList class="-mb-px items-stretch border-b-0">
                <TabsTrigger value="unremitted">Belum Setor</TabsTrigger>
                <TabsTrigger value="deposits">Daftar Setor</TabsTrigger>
              </TabsList>
            </div>

            <CardContent class="p-4">
              <TabsContent
                value="unremitted"
                class="space-y-4"
              >
                <UnremittedToolbar
                  v-model:source-filter="unremittedSourceFilter"
                  v-model:date-range="unremittedDateRange"
                  v-model:search="unremittedSearch"
                  v-model:deposit-date="selection.depositDate.value"
                  v-model:deposit-note="selection.depositNote.value"
                  :total-unremitted-amount="
                    selection.totalUnremittedAmount.value
                  "
                  :unremitted-count="unremitted.length"
                  :selected-count="selection.selectedReceipts.value.length"
                  :selected-total-amount="selection.selectedTotalAmount.value"
                  :selected-breakdown="selection.selectedBreakdown.value"
                  :can-create="canCreate"
                  :create-pending="createMutation.isPending.value"
                  :create-error="selection.createError.value"
                  @create="selection.handleCreateDeposit"
                />

                <UnremittedTab
                  :unremitted="unremitted"
                  :loading="unremittedLoading"
                  :error="unremittedError"
                  :all-selected="selection.allSelected.value"
                  :selected-keys="selection.selectedKeys"
                  @refetch="() => void refetchUnremitted()"
                  @toggle-all="selection.toggleSelectAll"
                  @toggle-item="selection.toggleItem"
                />
              </TabsContent>

              <TabsContent
                value="deposits"
                class="space-y-4"
              >
                <DepositsHistoryTab
                  v-model:page="depositsPage"
                  v-model:status-filter="depositsStatusFilter"
                  v-model:search="depositsSearch"
                  :deposits="deposits"
                  :deposits-meta="depositsMeta"
                  :loading="depositsLoading"
                  :error="depositsError"
                  :action-error="workflow.actionError.value"
                  :can-create="canCreate"
                  :can-approve="canApprove"
                  :submit-pending="submitMutation.isPending.value"
                  :receive-pending="receiveMutation.isPending.value"
                  @refetch="() => void refetchDeposits()"
                  @print="workflow.openPrintSlip"
                  @edit="workflow.openEditDraft"
                  @submit="workflow.handleSubmitDeposit"
                  @receive="workflow.handleReceiveDeposit"
                  @reject="workflow.openRejectDialog"
                />
              </TabsContent>
            </CardContent>
          </Card>
        </Tabs>
      </CardContent>
      <CardFooter plain />
    </Card>

    <DepositSlipPrintDialog
      v-model:open="workflow.printOpen.value"
      :deposit-id="workflow.printDepositId.value"
    />

    <EditDepositDialog
      v-model:edit-date="workflow.editDate.value"
      v-model:edit-note="workflow.editNote.value"
      :target="workflow.editTarget.value"
      :candidates="workflow.editCandidates.value"
      :selected-keys="workflow.editSelectedKeys"
      :error-message="workflow.editError.value"
      :submitting="updateMutation.isPending.value"
      @close="workflow.editTarget.value = null"
      @save="workflow.handleSaveEditDraft"
      @toggle-candidate="workflow.toggleEditCandidate"
    />

    <RejectDepositDialog
      v-model:rejection-reason="workflow.rejectionReason.value"
      :target="workflow.rejectTarget.value"
      :error-message="workflow.rejectError.value"
      :submitting="rejectMutation.isPending.value"
      @close="workflow.rejectTarget.value = null"
      @confirm="workflow.handleConfirmReject"
    />
  </div>
</template>
