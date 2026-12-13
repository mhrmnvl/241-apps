<script setup lang="ts">
import { computed, ref } from 'vue'
import { Filter, RefreshCw } from '@lucide/vue'
import { DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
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
import { formatAccountingDate } from '../../shared/format'
import FundCashbookFilterFields from '../components/FundCashbookFilterFields.vue'
import FundCashbookPrintTable from '../components/FundCashbookPrintTable.vue'
import FundCashbookSummaryStrip from '../components/FundCashbookSummaryStrip.vue'
import FundCategoryBreakdownCard from '../components/FundCategoryBreakdownCard.vue'
import ReportActions from '../components/ReportActions.vue'
import ReportPrintHeader from '../components/ReportPrintHeader.vue'
import { createCashbookColumns } from '../components/cashbookColumns'
import { useFundCashbookReport } from '../composables/useFundCashbookReport'
import { usePrintReport } from '../composables/usePrintReport'

const {
  canExport,
  page,
  pageSize,
  fundFilter,
  dateRange,
  activeFiltersCount,
  resetFilters,
  report,
  entries,
  categoryBreakdown,
  isPending,
  isError,
  refetch,
  funds,
  semesterPresets,
  exportMutation,
} = useFundCashbookReport()

const { printReport } = usePrintReport()
const filterOpen = ref(false)
const columns = computed(() => createCashbookColumns({ showFundColumn: false }))

const printSubtitle = computed(() => {
  if (!report.value) return undefined
  return `Periode ${formatAccountingDate(report.value.fromDate)} s.d. ${formatAccountingDate(report.value.toDate)}`
})

const fundLabel = computed(() => {
  if (!report.value?.fund) return 'Pos Dana: Semua Pos Dana'
  return `Pos Dana: ${report.value.fund.code} - ${report.value.fund.name}`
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
        <CardTitle size="lg">Buku Kas per Pos</CardTitle>
        <ReportActions
          class="shrink-0"
          :can-export="canExport"
          :disabled="isPending || isError"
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
            title="Laporan Buku Kas per Pos"
            :subtitle="printSubtitle"
            :fund-label="fundLabel"
          />

          <Alert
            v-if="isError"
            variant="destructive"
            role="alert"
            class="no-print"
          >
            <AlertTitle>Gagal memuat Buku Kas per Pos</AlertTitle>
            <AlertDescription
              class="flex flex-wrap items-center justify-between gap-2"
            >
              <span>
                Terjadi gangguan saat mengambil laporan buku kas per pos.
              </span>
              <Button
                type="button"
                variant="outline"
                @click="() => void refetch()"
              >
                <RefreshCw aria-hidden="true" />
                Muat Ulang
              </Button>
            </AlertDescription>
          </Alert>

          <FundCashbookSummaryStrip
            v-if="report"
            :report="report"
          />

          <DataTable
            v-if="!isError"
            class="no-print"
            mobile="cards"
            :columns="columns"
            :data="entries"
            :is-loading="isPending"
            :page="page"
            :page-size="pageSize"
            item-label="mutasi pos"
            @update:page="page = $event"
            @update:page-size="pageSize = $event"
          >
            <template #filters>
              <FundCashbookFilterFields
                v-model:fund-id="fundFilter"
                v-model:date-range="dateRange"
                :funds="funds"
                :semester-presets="semesterPresets"
                inline
              />
            </template>

            <template #mobile-filter>
              <Button
                type="button"
                variant="outline"
                class="relative shrink-0"
                data-testid="fund-cashbook-mobile-filter"
                @click="filterOpen = true"
              >
                <Filter aria-hidden="true" />
                Filter
                <span
                  v-if="activeFiltersCount"
                  class="absolute -top-1.5 -right-1.5 flex size-4 items-center justify-center rounded-full bg-primary text-xs text-primary-foreground"
                >
                  {{ activeFiltersCount }}
                </span>
              </Button>
            </template>

            <template #mobile-chips>
              <div
                v-if="activeFiltersCount"
                class="flex flex-wrap gap-2"
              >
                <Button
                  type="button"
                  variant="outline"
                  @click="resetFilters"
                >
                  Atur Ulang Filter ({{ activeFiltersCount }})
                </Button>
              </div>
            </template>

            <template #empty>
              <DataTableEmpty
                message="Belum ada mutasi kas pada pos dana dan periode yang dipilih."
              >
                <Button
                  v-if="activeFiltersCount"
                  type="button"
                  variant="outline"
                  @click="resetFilters"
                >
                  Atur Ulang Filter
                </Button>
              </DataTableEmpty>
            </template>
          </DataTable>

          <FundCategoryBreakdownCard
            v-if="report"
            :category-breakdown="categoryBreakdown"
          />

          <FundCashbookPrintTable
            v-if="report"
            :report="report"
            :entries="entries"
          />
        </div>
      </CardContent>
      <CardFooter
        plain
        class="no-print"
      />
    </Card>

    <FinanceFilterDialog
      v-model:open="filterOpen"
      title="Filter Buku Kas per Pos"
      description="Saring buku kas per pos berdasarkan pos dana dan rentang tanggal."
      @reset="resetFilters"
    >
      <FundCashbookFilterFields
        v-model:fund-id="fundFilter"
        v-model:date-range="dateRange"
        :funds="funds"
        :semester-presets="semesterPresets"
      />
    </FinanceFilterDialog>
  </div>
</template>
