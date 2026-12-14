<script setup lang="ts">
import { computed } from 'vue'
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
import { formatAccountingDate } from '../../shared/format'
import ActivityReportTab from '../components/ActivityReportTab.vue'
import BalanceSheetTab from '../components/BalanceSheetTab.vue'
import CashFlowTab from '../components/CashFlowTab.vue'
import GeneralLedgerTab from '../components/GeneralLedgerTab.vue'
import ReportActions from '../components/ReportActions.vue'
import ReportPrintHeader from '../components/ReportPrintHeader.vue'
import TrialBalanceTab from '../components/TrialBalanceTab.vue'
import {
  type AccountingReportTab,
  useAccountingReports,
} from '../composables/useAccountingReports'
import { usePrintReport } from '../composables/usePrintReport'

const {
  canExport,
  activeTab,
  dateRange,
  asOfDate,
  glAccountFilter,
  fundFilter,
  accounts,
  funds,
  semesterPresets,
  generalLedgerQuery,
  trialBalanceQuery,
  activityQuery,
  balanceSheetQuery,
  cashFlowQuery,
  isActivePending,
  isActiveError,
  exportMutation,
} = useAccountingReports()

const { printReport } = usePrintReport()

const TAB_TITLES: Record<AccountingReportTab, string> = {
  'general-ledger': 'Laporan Buku Besar',
  'trial-balance': 'Laporan Neraca Saldo',
  activity: 'Laporan Aktivitas (ISAK 35)',
  'balance-sheet': 'Laporan Posisi Keuangan / Neraca (ISAK 35)',
  'cash-flow': 'Laporan Arus Kas',
}

const printTitle = computed(() => TAB_TITLES[activeTab.value])

const printSubtitle = computed(() => {
  if (activeTab.value === 'balance-sheet') {
    return `Per tanggal ${formatAccountingDate(asOfDate.value)}`
  }
  return `Periode ${formatAccountingDate(dateRange.value.start)} s.d. ${formatAccountingDate(dateRange.value.end)}`
})

const printFundLabel = computed(() => {
  if (
    activeTab.value === 'activity' ||
    activeTab.value === 'balance-sheet' ||
    fundFilter.value === 'ALL'
  ) {
    return undefined
  }
  const found = funds.value.find((fund) => fund.id === fundFilter.value)
  return found ? `Pos Dana: ${found.code} - ${found.name}` : undefined
})
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader
        standard
        class="no-print"
      >
        <CardTitle size="lg">Buku Besar &amp; Neraca</CardTitle>
        <ReportActions
          class="shrink-0"
          :can-export="canExport"
          :disabled="isActivePending || isActiveError"
          :exporting="exportMutation.isPending.value"
          @print="printReport"
          @export="() => exportMutation.mutate()"
        />
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto px-4 pt-2 pb-4"
      >
        <div class="print-report shrink-0 space-y-4">
          <ReportPrintHeader
            class="print-only"
            :title="printTitle"
            :subtitle="printSubtitle"
            :fund-label="printFundLabel"
          />

          <Tabs v-model="activeTab">
            <TabsList class="no-print min-w-0 max-w-full">
              <TabsTrigger value="general-ledger">Buku Besar</TabsTrigger>
              <TabsTrigger value="trial-balance">Neraca Saldo</TabsTrigger>
              <TabsTrigger value="activity">Laporan Aktivitas</TabsTrigger>
              <TabsTrigger value="balance-sheet">Neraca</TabsTrigger>
              <TabsTrigger value="cash-flow">Arus Kas</TabsTrigger>
            </TabsList>

            <TabsContent
              value="general-ledger"
              class="pt-4"
            >
              <GeneralLedgerTab
                v-model:account-id="glAccountFilter"
                v-model:fund-id="fundFilter"
                v-model:date-range="dateRange"
                :accounts="accounts"
                :funds="funds"
                :semester-presets="semesterPresets"
                :report="generalLedgerQuery.data.value"
                :is-pending="generalLedgerQuery.isPending.value"
                :is-error="generalLedgerQuery.isError.value"
                :on-retry="() => void generalLedgerQuery.refetch()"
              />
            </TabsContent>

            <TabsContent
              value="trial-balance"
              class="pt-4"
            >
              <TrialBalanceTab
                v-model:fund-id="fundFilter"
                v-model:date-range="dateRange"
                :funds="funds"
                :semester-presets="semesterPresets"
                :report="trialBalanceQuery.data.value"
                :is-pending="trialBalanceQuery.isPending.value"
                :is-error="trialBalanceQuery.isError.value"
                :on-retry="() => void trialBalanceQuery.refetch()"
              />
            </TabsContent>

            <TabsContent
              value="activity"
              class="pt-4"
            >
              <ActivityReportTab
                v-model:date-range="dateRange"
                :semester-presets="semesterPresets"
                :report="activityQuery.data.value"
                :is-pending="activityQuery.isPending.value"
                :is-error="activityQuery.isError.value"
                :on-retry="() => void activityQuery.refetch()"
              />
            </TabsContent>

            <TabsContent
              value="balance-sheet"
              class="pt-4"
            >
              <BalanceSheetTab
                v-model:as-of-date="asOfDate"
                :semester-presets="semesterPresets"
                :report="balanceSheetQuery.data.value"
                :is-pending="balanceSheetQuery.isPending.value"
                :is-error="balanceSheetQuery.isError.value"
                :on-retry="() => void balanceSheetQuery.refetch()"
              />
            </TabsContent>

            <TabsContent
              value="cash-flow"
              class="pt-4"
            >
              <CashFlowTab
                v-model:fund-id="fundFilter"
                v-model:date-range="dateRange"
                :funds="funds"
                :semester-presets="semesterPresets"
                :report="cashFlowQuery.data.value"
                :is-pending="cashFlowQuery.isPending.value"
                :is-error="cashFlowQuery.isError.value"
                :on-retry="() => void cashFlowQuery.refetch()"
              />
            </TabsContent>
          </Tabs>
        </div>
      </CardContent>
      <CardFooter
        plain
        class="no-print"
      />
    </Card>
  </div>
</template>
