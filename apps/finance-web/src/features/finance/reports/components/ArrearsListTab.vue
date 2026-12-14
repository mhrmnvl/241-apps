<script setup lang="ts">
import { Filter, RefreshCw } from '@lucide/vue'
import { DataTable, DataTableEmpty, SearchInput } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import type {
  AcademicYearRefItem,
  ArrearsPayerItem,
  ArrearsReport,
  ArrearsStudentStatus,
  FundItem,
  TableColumn,
} from '../../shared/types'
import ArrearsFilterFields from './ArrearsFilterFields.vue'
import ArrearsPrintTable from './ArrearsPrintTable.vue'
import ArrearsSummaryStrip from './ArrearsSummaryStrip.vue'
import ReportPrintHeader from './ReportPrintHeader.vue'

defineProps<{
  report: ArrearsReport | undefined
  items: ArrearsPayerItem[]
  columns: TableColumn<ArrearsPayerItem>[]
  isFetching: boolean
  isError: boolean
  activeFiltersCount: number
  funds: FundItem[]
  academicYears: AcademicYearRefItem[]
  gradeOptions: string[]
  printSubtitle?: string
  selectedFundLabel?: string
}>()

const page = defineModel<number>('page', { required: true })
const pageSize = defineModel<number>('pageSize', { required: true })
const payerKindFilter = defineModel<'ALL' | ArrearsPayerItem['payerKind']>(
  'payerKindFilter',
  { required: true },
)
const studentStatusFilter = defineModel<'ALL' | ArrearsStudentStatus>(
  'studentStatusFilter',
  { required: true },
)
const fundFilter = defineModel<string>('fundFilter', { required: true })
const academicYearFilter = defineModel<string>('academicYearFilter', {
  required: true,
})
const overdueOnlyFilter = defineModel<'ALL' | 'OVERDUE'>('overdueOnlyFilter', {
  required: true,
})
const gradeFilter = defineModel<string>('gradeFilter', { required: true })
const asOfDate = defineModel<string>('asOfDate', { required: true })
const search = defineModel<string>('search', { required: true })

const emit = defineEmits<{
  refetch: []
  resetFilters: []
  openFilter: []
  rowClick: [row: ArrearsPayerItem]
}>()
</script>

<template>
  <div class="print-report shrink-0 space-y-4">
    <ReportPrintHeader
      class="print-only"
      title="Laporan Tunggakan & Piutang Santri"
      :subtitle="printSubtitle"
      :fund-label="selectedFundLabel"
    />

    <Alert
      v-if="isError"
      variant="destructive"
      role="alert"
      class="no-print"
    >
      <AlertTitle>Gagal memuat Laporan Tunggakan &amp; Piutang</AlertTitle>
      <AlertDescription
        class="flex flex-wrap items-center justify-between gap-2"
      >
        <span>Terjadi gangguan saat mengambil rekap piutang terbuka.</span>
        <Button
          type="button"
          variant="outline"
          data-testid="arrears-retry"
          @click="emit('refetch')"
        >
          <RefreshCw aria-hidden="true" />
          Muat Ulang
        </Button>
      </AlertDescription>
    </Alert>

    <ArrearsSummaryStrip
      v-if="report && !isError"
      :report="report"
    />

    <DataTable
      v-if="!isError"
      class="no-print"
      mobile="cards"
      :columns="columns"
      :data="items"
      :is-loading="isFetching"
      :page="page"
      :page-size="pageSize"
      item-label="pembayar"
      @update:page="page = $event"
      @update:page-size="pageSize = $event"
      @row-click="emit('rowClick', $event)"
    >
      <template #filters>
        <ArrearsFilterFields
          v-model:payer-kind="payerKindFilter"
          v-model:student-status="studentStatusFilter"
          v-model:fund-id="fundFilter"
          v-model:academic-year-id="academicYearFilter"
          v-model:overdue-only="overdueOnlyFilter"
          v-model:grade-name="gradeFilter"
          v-model:as-of-date="asOfDate"
          :funds="funds"
          :academic-years="academicYears"
          :grade-options="gradeOptions"
          inline
        />
      </template>

      <template #header-right>
        <SearchInput
          v-model="search"
          class="sm:w-44"
          label="Cari nama atau kode pembayar"
        />
      </template>

      <template #mobile-filter>
        <Button
          type="button"
          variant="outline"
          class="relative shrink-0"
          data-testid="arrears-mobile-filter"
          @click="emit('openFilter')"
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

      <template #mobile-toolbar>
        <SearchInput
          v-model="search"
          class="w-full"
          label="Cari nama atau kode pembayar"
        />
      </template>

      <template #mobile-chips>
        <div
          v-if="activeFiltersCount"
          class="flex flex-wrap gap-2"
        >
          <Button
            type="button"
            variant="outline"
            @click="emit('resetFilters')"
          >
            Atur Ulang Filter ({{ activeFiltersCount }})
          </Button>
        </div>
      </template>

      <template #empty>
        <DataTableEmpty
          :message="
            activeFiltersCount || search
              ? 'Tidak ada data piutang yang cocok dengan filter saat ini.'
              : 'Tidak ada piutang terbuka per tanggal yang dipilih.'
          "
        >
          <Button
            v-if="activeFiltersCount || search"
            type="button"
            variant="outline"
            @click="emit('resetFilters')"
          >
            Atur Ulang Filter
          </Button>
        </DataTableEmpty>
      </template>
    </DataTable>

    <ArrearsPrintTable
      v-if="report && !isError"
      :report="report"
      :items="items"
    />
  </div>
</template>
