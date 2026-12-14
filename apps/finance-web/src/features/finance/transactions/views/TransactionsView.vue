<script setup lang="ts">
import { computed } from 'vue'
import { Download, Plus } from '@lucide/vue'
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
import VoidReasonDialog from '../../shared/components/VoidReasonDialog.vue'
import TransactionDetailDialog from '../components/TransactionDetailDialog.vue'
import TransactionFilterFields from '../components/TransactionFilterFields.vue'
import TransactionsTable from '../components/TransactionsTable.vue'
import { createTransactionColumns } from '../components/transactionColumns'
import { useTransactions } from '../composables/useTransactions'
import { useTransactionsDialogs } from '../composables/useTransactionsDialogs'

const state = useTransactions()
const cashAccountsById = computed(
  () => new Map(state.cashAccounts.value.map((item) => [item.id, item])),
)
const fundsById = computed(
  () => new Map(state.funds.value.map((item) => [item.id, item])),
)

const dialogs = useTransactionsDialogs({
  transactions: state.transactions,
  cashAccountsById,
  fundsById,
  submit: (id) => state.submitMutation.mutateAsync(id),
  voidTx: (p) => state.voidMutation.mutateAsync(p),
})

const columns = computed(() =>
  createTransactionColumns({
    cashAccountsById: cashAccountsById.value,
    fundsById: fundsById.value,
    canEdit: state.canCreate.value,
    canSubmit: state.canSubmit.value,
    canVoid: state.canVoid.value,
    onView: dialogs.openDetail,
    onEdit: dialogs.openEdit,
    onSubmit: (tx) => {
      void dialogs.handleSubmitRow(tx)
    },
    onVoid: dialogs.openVoid,
    onDownloadProof: (tx) => {
      void state.downloadProof(tx)
    },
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
        <CardTitle size="lg">Kas Harian</CardTitle>
        <div class="flex shrink-0 flex-wrap items-center gap-2">
          <Button
            v-if="state.canRead.value && state.transactions.value.length > 0"
            type="button"
            variant="outline"
            data-testid="export-transactions-button"
            @click="dialogs.handleExportCsv"
          >
            <Download aria-hidden="true" />
            Unduh Excel
          </Button>
          <Button
            v-if="state.canCreate.value"
            type="button"
            class="shrink-0"
            data-testid="add-transaction-button"
            @click="dialogs.openCreate"
          >
            <Plus aria-hidden="true" />
            Tambah
          </Button>
        </div>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto px-4 pt-2 pb-4"
      >
        <Alert
          v-if="!state.canRead.value"
          class="shrink-0"
          data-testid="transactions-no-read-alert"
        >
          <AlertTitle>Akses daftar transaksi tidak tersedia</AlertTitle>
          <AlertDescription>
            Anda belum memiliki izin membaca daftar kas harian
            (finance-transactions.read).
          </AlertDescription>
        </Alert>

        <Alert
          v-else-if="state.isError.value"
          variant="destructive"
          role="alert"
          class="shrink-0"
        >
          <AlertTitle>Gagal memuat transaksi kas</AlertTitle>
          <AlertDescription class="flex items-center justify-between gap-2">
            <span>
              Terjadi gangguan saat mengambil daftar transaksi kas harian.
            </span>
            <Button
              type="button"
              variant="outline"
              @click="() => void state.refetch()"
            >
              Muat Ulang
            </Button>
          </AlertDescription>
        </Alert>

        <TransactionsTable
          v-else
          v-model:page="state.page.value"
          v-model:page-size="state.pageSize.value"
          v-model:sort="state.sort.value"
          v-model:direction-filter="state.directionFilter.value"
          v-model:status-filter="state.statusFilter.value"
          v-model:fund-filter="state.fundFilter.value"
          v-model:date-range="state.dateRange.value"
          v-model:search="state.search.value"
          :columns="columns"
          :transactions="state.transactions.value"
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

    <FinanceFilterDialog
      v-model:open="dialogs.filterOpen.value"
      title="Filter Transaksi Kas"
      description="Saring daftar transaksi berdasarkan arah, status, pos dana, dan tanggal."
      @reset="state.resetFilters"
    >
      <TransactionFilterFields
        v-model:direction="state.directionFilter.value"
        v-model:status="state.statusFilter.value"
        v-model:fund-id="state.fundFilter.value"
        v-model:date-range="state.dateRange.value"
        :funds="state.funds.value"
      />
    </FinanceFilterDialog>

    <TransactionDetailDialog
      v-model:open="dialogs.detailOpen.value"
      :transaction="dialogs.detailTx.value"
      :cash-accounts-by-id="cashAccountsById"
      :funds-by-id="fundsById"
      :can-create="state.canCreate.value"
      :can-submit="state.canSubmit.value"
      :can-void="state.canVoid.value"
      :submitting="state.submitMutation.isPending.value"
      :uploading-proof="state.uploadProofMutation.isPending.value"
      @submit="dialogs.handleSubmitRow"
      @void="dialogs.openVoid"
      @download-proof="(tx) => void state.downloadProof(tx)"
      @upload-proof="(payload) => state.uploadProofMutation.mutate(payload)"
    />

    <VoidReasonDialog
      :open="dialogs.voidTarget.value !== null"
      title="Batalkan Transaksi Kas"
      :document-number="dialogs.voidTarget.value?.documentNumber"
      :submitting="state.voidMutation.isPending.value"
      :error-message="dialogs.voidError.value"
      @update:open="(val) => val || (dialogs.voidTarget.value = null)"
      @submit="dialogs.handleVoid"
    />
  </div>
</template>
