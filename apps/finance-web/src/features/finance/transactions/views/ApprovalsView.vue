<script setup lang="ts">
import { computed } from 'vue'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import FinanceFilterDialog from '../../shared/components/FinanceFilterDialog.vue'
import ApprovalDetailDialog from '../components/ApprovalDetailDialog.vue'
import ApprovalFilterFields from '../components/ApprovalFilterFields.vue'
import ApprovalsTable from '../components/ApprovalsTable.vue'
import OverBudgetConfirmDialog from '../components/OverBudgetConfirmDialog.vue'
import RejectTransactionDialog from '../components/RejectTransactionDialog.vue'
import { createApprovalColumns } from '../components/approvalColumns'
import { useApprovals } from '../composables/useApprovals'
import { useApprovalsDialogs } from '../composables/useApprovalsDialogs'

const state = useApprovals()
const cashAccountsById = computed(
  () => new Map(state.cashAccounts.value.map((item) => [item.id, item])),
)
const fundsById = computed(
  () => new Map(state.funds.value.map((item) => [item.id, item])),
)

const dialogs = useApprovalsDialogs({
  selectedId: state.selectedId,
  fundsById,
  approve: (p) => state.approveMutation.mutateAsync(p),
  reject: (p) => state.rejectMutation.mutateAsync(p),
})

const columns = computed(() =>
  createApprovalColumns({
    fundsById: fundsById.value,
    onView: dialogs.openDetail,
    onApprove: (tx) => {
      void dialogs.approveItem(tx)
    },
    onReject: dialogs.openReject,
  }),
)
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Persetujuan Keluar</CardTitle>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto px-4 pt-2 pb-4"
      >
        <Alert
          v-if="!state.canRead.value"
          class="shrink-0"
          data-testid="approvals-no-read-alert"
        >
          <AlertTitle>Akses antrean persetujuan tidak tersedia</AlertTitle>
          <AlertDescription>
            Anda belum memiliki izin membaca daftar transaksi kas
            (finance-transactions.read).
          </AlertDescription>
        </Alert>

        <Alert
          v-else-if="state.isError.value"
          variant="destructive"
          role="alert"
          class="shrink-0"
        >
          <AlertTitle>Gagal memuat antrean persetujuan</AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>Daftar pengajuan pengeluaran kas gagal diambil.</span>
            <Button
              type="button"
              variant="outline"
              @click="() => void state.refetch()"
            >
              Muat Ulang
            </Button>
          </AlertDescription>
        </Alert>

        <ApprovalsTable
          v-else
          v-model:page="state.page.value"
          v-model:page-size="state.pageSize.value"
          v-model:sort="state.sort.value"
          v-model:fund-filter="state.fundFilter.value"
          v-model:date-range="state.dateRange.value"
          v-model:search="state.search.value"
          :columns="columns"
          :items="state.items.value"
          :is-pending="state.isPending.value"
          :total-items="state.totalItems.value"
          :funds="state.funds.value"
          :active-filters-count="state.activeFiltersCount.value"
          @row-click="dialogs.openDetail"
          @open-filter="dialogs.filterOpen.value = true"
          @reset-filters="state.resetFilters"
        />
      </CardContent>
      <CardFooter plain />
    </Card>

    <ApprovalDetailDialog
      v-model:open="dialogs.detailOpen.value"
      :transaction="state.selectedTransaction.value"
      :cash-accounts-by-id="cashAccountsById"
      :funds-by-id="fundsById"
      :approving="state.approveMutation.isPending.value"
      :rejecting="state.rejectMutation.isPending.value"
      @approve="(tx) => void dialogs.approveItem(tx)"
      @reject="dialogs.openReject"
      @download-proof="(tx) => void state.downloadProof(tx)"
    />

    <FinanceFilterDialog
      v-model:open="dialogs.filterOpen.value"
      title="Filter Persetujuan"
      description="Saring antrean persetujuan pengeluaran berdasarkan pos dana dan tanggal."
      @reset="state.resetFilters"
    >
      <ApprovalFilterFields
        v-model:fund-id="state.fundFilter.value"
        v-model:date-range="state.dateRange.value"
        :funds="state.funds.value"
      />
    </FinanceFilterDialog>

    <RejectTransactionDialog
      :open="dialogs.rejectTarget.value !== null"
      :document-number="dialogs.rejectTarget.value?.documentNumber"
      :submitting="state.rejectMutation.isPending.value"
      :error-message="dialogs.rejectError.value"
      @update:open="(val) => val || (dialogs.rejectTarget.value = null)"
      @submit="dialogs.handleReject"
    />

    <OverBudgetConfirmDialog
      :open="dialogs.overBudgetState.value !== null"
      :document-number="dialogs.overBudgetState.value?.tx.documentNumber"
      :fund-name="dialogs.overBudgetFundName.value"
      :category-name="dialogs.overBudgetCategoryName.value"
      :details="dialogs.overBudgetState.value?.details ?? null"
      :submitting="state.approveMutation.isPending.value"
      @update:open="(val) => val || (dialogs.overBudgetState.value = null)"
      @confirm="
        () =>
          dialogs.overBudgetState.value &&
          void dialogs.approveItem(dialogs.overBudgetState.value.tx, true)
      "
    />
  </div>
</template>
