<script setup lang="ts">
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref } from 'vue'
import { useRouter } from 'vue-router'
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
import FinanceFilterDialog from '../../shared/components/FinanceFilterDialog.vue'
import { usePrintReport } from '../../shared/composables/usePrintReport'
import type {
  ArrearsPayerItem,
  StudentBillsReportQuery,
} from '../../shared/types'
import ArrearsFilterFields from '../components/ArrearsFilterFields.vue'
import ArrearsListTab from '../components/ArrearsListTab.vue'
import ArrearsProgressTab from '../components/ArrearsProgressTab.vue'
import ReportActions from '../components/ReportActions.vue'
import StudentBillsDetailDialog from '../components/StudentBillsDetailDialog.vue'
import { createArrearsColumns } from '../components/arrearsColumns'
import { useArrearsReport } from '../composables/useArrearsReport'

const router = useRouter()

const {
  canExport,
  canCreatePayment,
  page,
  pageSize,
  payerKindFilter,
  studentStatusFilter,
  fundFilter,
  academicYearFilter,
  overdueOnlyFilter,
  gradeFilter,
  gradeOptions,
  asOfDate,
  search,
  activeFiltersCount,
  resetFilters,
  report,
  items,
  isFetching,
  isError,
  refetch,
  funds,
  academicYears,
  exportMutation,
} = useArrearsReport()

const { printReport } = usePrintReport()
const activeTab = ref('arrears')
const filterOpen = ref(false)
const detailOpen = ref(false)
const selectedUserId = ref<string | null>(null)

function openStudentDetail(item: ArrearsPayerItem) {
  selectedUserId.value = item.payerUserId
  detailOpen.value = true
}

function goToPay(payload: {
  payerUserId: string
  payerKind: ArrearsPayerItem['payerKind']
}) {
  detailOpen.value = false
  void router.push({
    name: 'finance-payments-new',
    query: {
      payerUserId: payload.payerUserId,
      payerKind: payload.payerKind,
    },
  })
}

const columns = computed(() =>
  createArrearsColumns({
    onView: openStudentDetail,
    canPay: canCreatePayment.value,
    onPay: (item) =>
      goToPay({
        payerUserId: item.payerUserId,
        payerKind: item.payerKind,
      }),
  }),
)

const studentDetailFilters = computed<StudentBillsReportQuery>(() => ({
  ...(asOfDate.value && { asOfDate: asOfDate.value }),
  ...(fundFilter.value !== 'ALL' && { fundId: fundFilter.value }),
  ...(academicYearFilter.value !== 'ALL' && {
    academicYearId: academicYearFilter.value,
  }),
}))

const printSubtitle = computed(() => {
  if (!report.value) return undefined
  return `Per tanggal ${formatDate(report.value.asOfDate)}`
})

const selectedFundLabel = computed(() => {
  if (fundFilter.value === 'ALL') return undefined
  const found = funds.value.find((fund) => fund.id === fundFilter.value)
  return found ? `Pos Dana: ${found.name}` : undefined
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
        <CardTitle size="lg">Tunggakan &amp; Piutang</CardTitle>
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
        class="flex min-h-0 flex-1 flex-col space-y-4 overflow-auto p-4"
      >
        <Tabs
          v-model="activeTab"
          class="shrink-0"
        >
          <Card
            gap="none"
            class="overflow-hidden"
          >
            <div
              class="no-print flex flex-row items-stretch justify-between gap-3 border-b bg-muted/30 px-4"
            >
              <TabsList class="-mb-px items-stretch border-b-0">
                <TabsTrigger value="arrears">Daftar Tunggakan</TabsTrigger>
                <TabsTrigger value="progress">Rekap Progres</TabsTrigger>
              </TabsList>
            </div>

            <CardContent variant="standard">
              <TabsContent value="arrears">
                <ArrearsListTab
                  v-model:page="page"
                  v-model:page-size="pageSize"
                  v-model:payer-kind-filter="payerKindFilter"
                  v-model:student-status-filter="studentStatusFilter"
                  v-model:fund-filter="fundFilter"
                  v-model:academic-year-filter="academicYearFilter"
                  v-model:overdue-only-filter="overdueOnlyFilter"
                  v-model:grade-filter="gradeFilter"
                  v-model:as-of-date="asOfDate"
                  v-model:search="search"
                  :report="report"
                  :items="items"
                  :columns="columns"
                  :is-fetching="isFetching"
                  :is-error="isError"
                  :active-filters-count="activeFiltersCount"
                  :funds="funds"
                  :academic-years="academicYears"
                  :grade-options="gradeOptions"
                  :print-subtitle="printSubtitle"
                  :selected-fund-label="selectedFundLabel"
                  @refetch="() => void refetch()"
                  @reset-filters="resetFilters"
                  @open-filter="filterOpen = true"
                  @row-click="openStudentDetail"
                />
              </TabsContent>

              <TabsContent value="progress">
                <ArrearsProgressTab
                  :active="activeTab === 'progress'"
                  :fund-id="fundFilter"
                  :academic-year-id="academicYearFilter"
                />
              </TabsContent>
            </CardContent>
          </Card>
        </Tabs>
      </CardContent>
      <CardFooter
        plain
        class="no-print"
      />
    </Card>

    <FinanceFilterDialog
      v-model:open="filterOpen"
      title="Filter Tunggakan & Piutang"
      description="Saring laporan piutang berdasarkan kategori pembayar, pos dana, tahun ajaran, jatuh tempo, dan tanggal."
      @reset="resetFilters"
    >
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
    </FinanceFilterDialog>

    <StudentBillsDetailDialog
      v-model:open="detailOpen"
      :user-id="selectedUserId"
      :filters="studentDetailFilters"
      :can-pay="canCreatePayment"
      @pay="goToPay"
    />
  </div>
</template>
