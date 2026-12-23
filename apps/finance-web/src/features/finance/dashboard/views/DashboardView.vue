<script setup lang="ts">
import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import { RefreshCw } from '@lucide/vue'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import DashboardActivityRecapCard from '../components/DashboardActivityRecapCard.vue'
import DashboardBudgetCard from '../components/DashboardBudgetCard.vue'
import DashboardCashSummaryCard from '../components/DashboardCashSummaryCard.vue'
import DashboardDailyReceiptsCard from '../components/DashboardDailyReceiptsCard.vue'
import DashboardFundsCard from '../components/DashboardFundsCard.vue'
import DashboardLoadingState from '../components/DashboardLoadingState.vue'
import DashboardMonthlyFlowsCard from '../components/DashboardMonthlyFlowsCard.vue'
import DashboardPendingApprovalsAlert from '../components/DashboardPendingApprovalsAlert.vue'
import DashboardReceivablesGrid from '../components/DashboardReceivablesGrid.vue'
import { useFinanceDashboard } from '../composables/useFinanceDashboard'

const {
  canViewApprovals,
  canViewBudgets,
  canViewReports,
  dailyDate,
  academicYearId,
  academicYears,
  dashboard,
  isPending,
  isError,
  refetch,
} = useFinanceDashboard()
</script>

<template>
  <div class="flex min-h-0 flex-1 flex-col">
    <Card
      gap="none"
      class="flex min-h-0 flex-1 flex-col overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Dasbor Keuangan</CardTitle>
      </CardHeader>

      <CardContent
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto px-4 pt-2 pb-4"
      >
        <DashboardLoadingState v-if="isPending" />

        <Alert
          v-else-if="isError"
          variant="destructive"
          role="alert"
          class="shrink-0"
        >
          <AlertTitle>Gagal memuat ringkasan keuangan</AlertTitle>
          <AlertDescription
            class="flex flex-wrap items-center justify-between gap-2"
          >
            <span>
              Terjadi gangguan saat mengambil saldo kas dan arus kas bulanan.
            </span>
            <Button
              type="button"
              variant="outline"
              data-testid="dashboard-retry"
              @click="() => void refetch()"
            >
              <RefreshCw aria-hidden="true" />
              Muat Ulang
            </Button>
          </AlertDescription>
        </Alert>

        <template v-else-if="dashboard">
          <div
            class="grid shrink-0 gap-4"
            :class="canViewApprovals ? 'lg:grid-cols-[1.2fr_1fr]' : ''"
          >
            <Card gap="none">
              <CardHeader standard>
                <CardTitle size="md">Total Saldo Kas &amp; Bank</CardTitle>
              </CardHeader>
              <CardContent variant="standard">
                <p class="text-2xl font-semibold text-foreground tabular-nums">
                  {{ formatRupiah(dashboard.totalCashBalance) }}
                </p>
                <p
                  class="mt-1 text-control font-medium text-foreground tabular-nums"
                >
                  Total Pos: {{ formatRupiah(dashboard.totalFundCashBalance) }}
                </p>
                <p class="mt-1 text-control text-muted-foreground">
                  Akumulasi saldo buku seluruh akun kas tunai dan rekening bank
                  aktif maupun historis.
                </p>
              </CardContent>
            </Card>

            <DashboardPendingApprovalsAlert
              v-if="canViewApprovals"
              :pending-approval-count="dashboard.pendingApprovalCount"
            />
          </div>

          <DashboardDailyReceiptsCard
            v-model:date="dailyDate"
            class="shrink-0"
            :daily-receipts="dashboard.dailyReceipts"
          />

          <DashboardReceivablesGrid
            :active-student-receivables="dashboard.activeStudentReceivables"
            :alumni-receivables="dashboard.alumniReceivables"
            :alumni-receivable-count="dashboard.alumniReceivableCount"
            :overdue-receivables="dashboard.overdueReceivables"
            :total-receivables="dashboard.totalReceivables"
            :can-view-reports="canViewReports"
          />

          <div class="grid shrink-0 gap-4 md:grid-cols-2">
            <Card
              gap="none"
              data-testid="dashboard-savings-liability-card"
            >
              <CardHeader standard>
                <CardTitle size="md">Total Titipan Tabungan</CardTitle>
              </CardHeader>
              <CardContent variant="standard">
                <p class="text-2xl font-semibold text-foreground tabular-nums">
                  {{ formatRupiah(dashboard.totalSavingsLiability) }}
                </p>
                <p class="mt-1 text-control text-muted-foreground">
                  Total saldo aktif rekening tabungan santri yang dikelola pada
                  pos Tabungan.
                </p>
              </CardContent>
            </Card>

            <DashboardBudgetCard
              :active-budget-absorption-percent="
                dashboard.activeBudgetAbsorptionPercent
              "
              :over-budget-categories-count="
                dashboard.overBudgetCategoriesCount
              "
              :can-view-budgets="canViewBudgets"
            />
          </div>

          <div class="grid shrink-0 gap-4 lg:grid-cols-2">
            <DashboardCashSummaryCard :cash-accounts="dashboard.cashAccounts" />
            <DashboardFundsCard :funds="dashboard.funds" />
          </div>

          <DashboardMonthlyFlowsCard
            class="shrink-0"
            :monthly-series="dashboard.monthlySeries"
          />

          <DashboardActivityRecapCard
            v-model:academic-year-id="academicYearId"
            class="shrink-0"
            :recaps="dashboard.activityRecapsByClass"
            :academic-years="academicYears"
          />
        </template>
      </CardContent>
      <CardFooter plain />
    </Card>
  </div>
</template>
