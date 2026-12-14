<script setup lang="ts">
import { computed, ref } from 'vue'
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
import VoidReasonDialog from '../../shared/components/VoidReasonDialog.vue'
import { isOperationalFund } from '../../shared/format'
import CashTransferFormDialog from '../components/CashTransferFormDialog.vue'
import FundTransferFormDialog from '../components/FundTransferFormDialog.vue'
import TransferTabPanel from '../components/TransferTabPanel.vue'
import { createCashTransferColumns } from '../components/cashTransferColumns'
import { createFundTransferColumns } from '../components/fundTransferColumns'
import { useTransfers } from '../composables/useTransfers'
import { useTransfersDialogs } from '../composables/useTransfersDialogs'

const t = useTransfers()
const activeTab = ref(
  !t.canReadCashTransfers.value && t.canReadFundTransfers.value
    ? 'fund'
    : 'cash',
)

const cashAccountsById = computed(
  () => new Map(t.cashAccounts.value.map((item) => [item.id, item])),
)
const fundsById = computed(
  () => new Map(t.funds.value.map((item) => [item.id, item])),
)
const operationalFunds = computed(() => t.funds.value.filter(isOperationalFund))

const dialogs = useTransfersDialogs({
  createCashTransfer: (p) => t.createCashTransferMutation.mutateAsync(p),
  voidCashTransfer: (p) => t.voidCashTransferMutation.mutateAsync(p),
  createFundTransfer: (p) => t.createFundTransferMutation.mutateAsync(p),
  voidFundTransfer: (p) => t.voidFundTransferMutation.mutateAsync(p),
})

const cashColumns = computed(() =>
  createCashTransferColumns({
    cashAccountsById: cashAccountsById.value,
    fundsById: fundsById.value,
    canVoid: t.canVoidCashTransfer.value,
    onVoid: (row) => dialogs.openVoid('cash', row.id, row.documentNumber),
  }),
)

const fundColumns = computed(() =>
  createFundTransferColumns({
    cashAccountsById: cashAccountsById.value,
    fundsById: fundsById.value,
    canVoid: t.canManageFundTransfer.value,
    onVoid: (row) => dialogs.openVoid('fund', row.id, row.documentNumber),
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
        <CardTitle size="lg">Pindah Kas &amp; Pos</CardTitle>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto px-4 pt-2 pb-4"
      >
        <Tabs
          v-model="activeTab"
          class="shrink-0"
        >
          <TabsList>
            <TabsTrigger value="cash">Pindah Kas</TabsTrigger>
            <TabsTrigger value="fund">Pindah Pos</TabsTrigger>
          </TabsList>

          <TabsContent
            value="cash"
            class="pt-4"
          >
            <TransferTabPanel
              v-model:page="t.cashPage.value"
              v-model:page-size="t.cashPageSize.value"
              v-model:sort="t.cashSort.value"
              v-model:status-filter="t.cashStatus.value"
              v-model:cash-account-filter="t.cashCashFilter.value"
              v-model:fund-filter="t.cashFundFilter.value"
              v-model:date-range="t.cashDateRange.value"
              title="Pindah Kas"
              item-label="pindah kas"
              empty-message="Belum ada catatan pindah kas antar rekening."
              error-title="Gagal memuat daftar pindah kas"
              mobile-filter-test-id="cash-transfers-mobile-filter"
              add-test-id="add-cash-transfer-button"
              :columns="cashColumns"
              :rows="t.cashTransfers.value"
              :total-items="t.cashTotalItems.value"
              :is-loading="t.cashPending.value"
              :is-error="t.cashError.value"
              :can-read="t.canReadCashTransfers.value"
              no-read-message="Anda belum memiliki izin membaca daftar pindah kas (finance-transactions.read)."
              :can-add="t.canCreateCashTransfer.value"
              :cash-accounts="t.cashAccounts.value"
              :funds="t.funds.value"
              @add="dialogs.openCashDialog"
              @retry="() => void t.refetchCash()"
            />
          </TabsContent>

          <TabsContent
            value="fund"
            class="pt-4"
          >
            <TransferTabPanel
              v-model:page="t.fundPage.value"
              v-model:page-size="t.fundPageSize.value"
              v-model:sort="t.fundSort.value"
              v-model:status-filter="t.fundStatus.value"
              v-model:cash-account-filter="t.fundCashFilter.value"
              v-model:fund-filter="t.fundFundFilter.value"
              v-model:date-range="t.fundDateRange.value"
              title="Pindah Pos"
              item-label="pindah pos"
              empty-message="Belum ada catatan pindah pos dana operasional."
              error-title="Gagal memuat daftar pindah pos"
              mobile-filter-test-id="fund-transfers-mobile-filter"
              add-test-id="add-fund-transfer-button"
              :columns="fundColumns"
              :rows="t.fundTransfers.value"
              :total-items="t.fundTotalItems.value"
              :is-loading="t.fundPending.value"
              :is-error="t.fundError.value"
              :can-read="t.canReadFundTransfers.value"
              no-read-message="Anda belum memiliki izin membaca daftar pindah pos (finance-fund-transfers.read)."
              :can-add="t.canManageFundTransfer.value"
              :cash-accounts="t.cashAccounts.value"
              :funds="operationalFunds"
              @add="dialogs.openFundDialog"
              @retry="() => void t.refetchFund()"
            />
          </TabsContent>
        </Tabs>
      </CardContent>
      <CardFooter plain />
    </Card>

    <CashTransferFormDialog
      v-model:open="dialogs.cashDialogOpen.value"
      :cash-accounts="t.cashAccounts.value"
      :funds="t.funds.value"
      :submitting="t.createCashTransferMutation.isPending.value"
      :error-message="dialogs.cashFormError.value"
      @submit="dialogs.handleCreateCashTransfer"
    />

    <FundTransferFormDialog
      v-model:open="dialogs.fundDialogOpen.value"
      :cash-accounts="t.cashAccounts.value"
      :funds="t.funds.value"
      :submitting="t.createFundTransferMutation.isPending.value"
      :error-message="dialogs.fundFormError.value"
      @submit="dialogs.handleCreateFundTransfer"
    />

    <VoidReasonDialog
      :open="dialogs.voidTarget.value !== null"
      :title="
        dialogs.voidTarget.value?.kind === 'cash'
          ? 'Batalkan Pindah Kas'
          : 'Batalkan Pindah Pos'
      "
      :confirm-label="
        dialogs.voidTarget.value?.kind === 'cash'
          ? 'Batalkan Pindah Kas'
          : 'Batalkan Pindah Pos'
      "
      :document-number="dialogs.voidTarget.value?.documentNumber"
      :submitting="
        t.voidCashTransferMutation.isPending.value ||
        t.voidFundTransferMutation.isPending.value
      "
      :error-message="dialogs.voidError.value"
      @update:open="(val) => val || (dialogs.voidTarget.value = null)"
      @submit="dialogs.handleVoid"
    />
  </div>
</template>
