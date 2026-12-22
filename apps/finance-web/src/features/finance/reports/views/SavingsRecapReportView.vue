<script setup lang="ts">
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref } from 'vue'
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
import { usePrintReport } from '../../shared/composables/usePrintReport'
import type { SavingsRecapItem } from '../../shared/types'
import ReportActions from '../components/ReportActions.vue'
import ReportPrintHeader from '../components/ReportPrintHeader.vue'
import SavingsRecapDialogs from '../components/SavingsRecapDialogs.vue'
import SavingsRecapPrintTable from '../components/SavingsRecapPrintTable.vue'
import SavingsRecapSummaryStrip from '../components/SavingsRecapSummaryStrip.vue'
import SavingsRecapTable from '../components/SavingsRecapTable.vue'
import { createSavingsRecapColumns } from '../components/savingsRecapColumns'
import { useSavingsRecapReport } from '../composables/useSavingsRecapReport'

const {
  canExport,
  page,
  pageSize,
  asOfDate,
  activeStatusFilter,
  search,
  activeFiltersCount,
  resetFilters,
  report,
  items,
  isFetching,
  isError,
  refetch,
  exportMutation,
} = useSavingsRecapReport()

const { printReport } = usePrintReport()
const filterOpen = ref(false)
const cardDialogOpen = ref(false)
const selectedUserId = ref<string | null>(null)

function openSavingsCard(item: SavingsRecapItem) {
  selectedUserId.value = item.userId
  cardDialogOpen.value = true
}

const columns = computed(() =>
  createSavingsRecapColumns({
    onViewCard: openSavingsCard,
  }),
)

const printSubtitle = computed(() => {
  if (!report.value) return undefined
  return `Per tanggal ${formatDate(report.value.asOfDate)}`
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
        <CardTitle size="lg">Rekap Tabungan</CardTitle>
        <ReportActions
          class="shrink-0"
          :can-export="canExport"
          :disabled="isFetching || isError"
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
            title="Laporan Rekap Tabungan Santri"
            :subtitle="printSubtitle"
          />

          <Alert
            v-if="isError"
            variant="destructive"
            role="alert"
            class="no-print"
          >
            <AlertTitle>Gagal memuat Rekap Tabungan Santri</AlertTitle>
            <AlertDescription
              class="flex flex-wrap items-center justify-between gap-2"
            >
              <span>
                Terjadi gangguan saat mengambil rekap saldo tabungan santri.
              </span>
              <Button
                type="button"
                variant="outline"
                data-testid="savings-recap-retry"
                @click="() => void refetch()"
              >
                <RefreshCw aria-hidden="true" />
                Muat Ulang
              </Button>
            </AlertDescription>
          </Alert>

          <SavingsRecapSummaryStrip
            v-if="report && !isError"
            :report="report"
          />

          <SavingsRecapTable
            v-if="!isError"
            v-model:page="page"
            v-model:page-size="pageSize"
            v-model:as-of-date="asOfDate"
            v-model:active-status-filter="activeStatusFilter"
            v-model:search="search"
            :columns="columns"
            :items="items"
            :is-fetching="isFetching"
            :active-filters-count="activeFiltersCount"
            @open-filter="filterOpen = true"
            @reset-filters="resetFilters"
            @row-click="openSavingsCard"
          />

          <SavingsRecapPrintTable
            v-if="report && !isError"
            :report="report"
            :items="items"
          />
        </div>
      </CardContent>
      <CardFooter
        plain
        class="no-print"
      />
    </Card>

    <SavingsRecapDialogs
      v-model:filter-open="filterOpen"
      v-model:card-dialog-open="cardDialogOpen"
      v-model:as-of-date="asOfDate"
      v-model:active-status="activeStatusFilter"
      :selected-user-id="selectedUserId"
      @reset="resetFilters"
    />
  </div>
</template>
