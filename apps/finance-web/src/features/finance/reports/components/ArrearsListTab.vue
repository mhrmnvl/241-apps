<script setup lang="ts">
import { computed } from 'vue'
import {
  activeFilter,
  DataTable,
  DataTableEmpty,
  SearchInput,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Button } from '@mts241alikhlash/ui/button'
import { formatDate, todayWib } from '@mts241alikhlash/web-shared/utils/format'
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
import {
  ARREARS_STUDENT_STATUS_LABELS,
  PAYER_KIND_LABELS,
} from '../../shared/config'

const props = defineProps<{
  report: ArrearsReport | undefined
  items: ArrearsPayerItem[]
  columns: TableColumn<ArrearsPayerItem>[]
  isFetching: boolean
  isError: boolean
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
  rowClick: [row: ArrearsPayerItem]
}>()

const activeFilters = computed(() => [
  ...activeFilter('Kategori', payerKindFilter, PAYER_KIND_LABELS),
  ...activeFilter('Pos Dana', fundFilter, props.funds),
  ...activeFilter('Tahun Ajaran', academicYearFilter, props.academicYears),
  ...activeFilter('Jatuh Tempo', overdueOnlyFilter, {
    OVERDUE: 'Menunggak Saja',
  }),
  ...activeFilter('Tingkat / Kelas', gradeFilter, (name) => name),
  ...activeFilter(
    'Status Siswa',
    studentStatusFilter,
    ARREARS_STUDENT_STATUS_LABELS,
  ),
  ...(asOfDate.value
    ? activeFilter('Per Tanggal', asOfDate, formatDate, todayWib())
    : []),
])
</script>

<template>
  <div class="print-report shrink-0 space-y-4">
    <ReportPrintHeader
      class="print-only"
      title="Laporan Tunggakan & Piutang Siswa"
      :subtitle="printSubtitle"
      :fund-label="selectedFundLabel"
    />

    <ServiceUnavailable
      v-if="isError"
      class="no-print"
      data-testid="arrears-retry"
      subject="Laporan Tunggakan &amp; Piutang"
      message="Terjadi gangguan saat mengambil rekap piutang terbuka."
      :retry="() => emit('refetch')"
    />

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
      :active-filters="activeFilters"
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
        />
      </template>

      <template #search>
        <SearchInput
          v-model="search"
          label="Cari nama atau kode pembayar"
        />
      </template>

      <template #empty>
        <DataTableEmpty
          :message="
            activeFilters.length || search
              ? 'Tidak ada data piutang yang cocok dengan filter saat ini.'
              : 'Tidak ada piutang terbuka per tanggal yang dipilih.'
          "
        >
          <Button
            v-if="activeFilters.length || search"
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
