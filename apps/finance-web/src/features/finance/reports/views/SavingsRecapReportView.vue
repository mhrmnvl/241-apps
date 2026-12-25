<script setup lang="ts">
import { PageCard, ServiceUnavailable } from '@mts241alikhlash/ui'
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref } from 'vue'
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
  <PageCard title="Rekap Tabungan">
    <template #actions>
      <ReportActions
        class="shrink-0"
        :can-export="canExport"
        :disabled="isFetching || isError"
        :exporting="exportMutation.isPending.value"
        @print="printReport"
        @export="() => exportMutation.mutate()"
      />
    </template>

    <div class="print-report shrink-0 space-y-4">
      <ReportPrintHeader
        class="print-only"
        title="Laporan Rekap Tabungan Santri"
        :subtitle="printSubtitle"
      />

      <ServiceUnavailable
        v-if="isError"
        class="no-print"
        data-testid="savings-recap-retry"
        subject="Rekap Tabungan Santri"
        message="Terjadi gangguan saat mengambil rekap saldo tabungan santri."
        :retry="() => void refetch()"
      />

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

    <template #dialogs>
      <SavingsRecapDialogs
        v-model:filter-open="filterOpen"
        v-model:card-dialog-open="cardDialogOpen"
        v-model:as-of-date="asOfDate"
        v-model:active-status="activeStatusFilter"
        :selected-user-id="selectedUserId"
        @reset="resetFilters"
      />
    </template>
  </PageCard>
</template>
