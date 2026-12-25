<script setup lang="ts">
import { inject } from 'vue'
import {
  Tabs,
  TabsContent,
  TabsList,
  TabsTrigger,
} from '@mts241alikhlash/ui/tabs'
import type {
  StudentBillItem,
  StudentPaymentItem,
  StudentSavingsTransactionItem,
  TableColumn,
  TransferConfirmationItem,
} from '@/features/finance/shared/types'
import { MY_FINANCE_KEY } from '../composables/useMyFinance'
import MyBillsTab from './MyBillsTab.vue'
import MyPaymentsTab from './MyPaymentsTab.vue'
import MySavingsTab from './MySavingsTab.vue'
import MyTransferConfirmationsTab from './MyTransferConfirmationsTab.vue'

defineProps<{
  billColumns: TableColumn<StudentBillItem>[]
  paymentColumns: TableColumn<StudentPaymentItem>[]
  savingsColumns: TableColumn<StudentSavingsTransactionItem>[]
}>()

const emit = defineEmits<{
  openBillFilter: []
  openPaymentFilter: []
  openSavingsFilter: []
  openBillDetail: [bill: StudentBillItem]
  openReceipt: [payment: StudentPaymentItem]
  openTransferDialog: []
  copyAccountNumber: [accountNumber: string]
  downloadTransferProof: [item: TransferConfirmationItem]
}>()

const injected = inject(MY_FINANCE_KEY)
if (!injected) {
  throw new Error('MyFinanceTabs requires MY_FINANCE_KEY provider')
}
const state = injected
</script>

<template>
  <Tabs
    v-model="state.activeTab.value"
    class="shrink-0"
  >
    <TabsList class="min-w-0 max-w-full">
      <TabsTrigger
        v-if="state.canReadBills.value"
        value="bills"
      >
        Tagihan &amp; Cicilan
      </TabsTrigger>
      <TabsTrigger
        v-if="state.canReadBills.value"
        value="payments"
      >
        Riwayat &amp; Kuitansi
      </TabsTrigger>
      <TabsTrigger
        v-if="state.canReadBills.value"
        value="transfers"
      >
        Konfirmasi Transfer
      </TabsTrigger>
      <TabsTrigger
        v-if="state.canReadSavings.value"
        value="savings"
      >
        Tabungan Saya
      </TabsTrigger>
    </TabsList>

    <TabsContent
      v-if="state.canReadBills.value"
      value="bills"
      class="pt-4"
    >
      <MyBillsTab
        v-model:page="state.billsPage.value"
        v-model:page-size="state.billsPageSize.value"
        v-model:sort="state.billsSort.value"
        v-model:status-filter="state.billStatusFilter.value"
        v-model:schedule-filter="state.billScheduleFilter.value"
        :columns="billColumns"
        :bills="state.bills.value"
        :total-items="state.billsTotalItems.value"
        :is-loading="state.billsLoading.value"
        :is-error="state.billsError.value"
        :active-filters-count="state.activeBillFiltersCount.value"
        @refetch="() => void state.refetchBills()"
        @reset-filters="state.resetBillFilters"
        @open-filter="emit('openBillFilter')"
        @row-click="emit('openBillDetail', $event)"
      />
    </TabsContent>

    <TabsContent
      v-if="state.canReadBills.value"
      value="payments"
      class="pt-4"
    >
      <MyPaymentsTab
        v-model:page="state.paymentsPage.value"
        v-model:page-size="state.paymentsPageSize.value"
        v-model:sort="state.paymentsSort.value"
        v-model:status-filter="state.paymentStatusFilter.value"
        v-model:date-range="state.paymentDateRange.value"
        :columns="paymentColumns"
        :payments="state.payments.value"
        :total-items="state.paymentsTotalItems.value"
        :is-loading="state.paymentsLoading.value"
        :is-error="state.paymentsError.value"
        :active-filters-count="state.activePaymentFiltersCount.value"
        @refetch="() => void state.refetchPayments()"
        @reset-filters="state.resetPaymentFilters"
        @open-filter="emit('openPaymentFilter')"
        @row-click="emit('openReceipt', $event)"
      />
    </TabsContent>

    <TabsContent
      v-if="state.canReadBills.value"
      value="transfers"
      class="pt-4"
    >
      <MyTransferConfirmationsTab
        v-model:page="state.transferPage.value"
        v-model:status-filter="state.transferStatusFilter.value"
        :bank-accounts="state.bankAccounts.value"
        :transfer-confirmations="state.transferConfirmations.value"
        :total-items="state.transferConfirmationsTotalItems.value"
        :page-size="state.transferConfirmationsPageSize.value"
        :is-loading="state.transferConfirmationsLoading.value"
        :is-error="state.transferConfirmationsError.value"
        @open-dialog="emit('openTransferDialog')"
        @copy-account-number="emit('copyAccountNumber', $event)"
        @refetch="() => void state.refetchTransferConfirmations()"
        @download-proof="emit('downloadTransferProof', $event)"
      />
    </TabsContent>

    <TabsContent
      v-if="state.canReadSavings.value"
      value="savings"
      class="space-y-4 pt-4"
    >
      <MySavingsTab
        v-model:page="state.savingsPage.value"
        v-model:page-size="state.savingsPageSize.value"
        v-model:sort="state.savingsSort.value"
        v-model:type-filter="state.savingsTypeFilter.value"
        v-model:status-filter="state.savingsStatusFilter.value"
        v-model:date-range="state.savingsDateRange.value"
        :columns="savingsColumns"
        :transactions="state.savingsTransactions.value"
        :meta="state.savingsMeta.value"
        :total-items="state.savingsTotalItems.value"
        :is-loading="state.savingsLoading.value"
        :is-error="state.savingsError.value"
        :active-filters-count="state.activeSavingsFiltersCount.value"
        @open-filter="emit('openSavingsFilter')"
        @reset-filters="state.resetSavingsFilters"
      />
    </TabsContent>
  </Tabs>
</template>
