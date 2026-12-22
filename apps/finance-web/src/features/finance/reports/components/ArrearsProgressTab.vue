<script setup lang="ts">
import { downloadCsv } from '@mts241alikhlash/web-shared/utils/download'
import { formatNumber } from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { AlertTriangle, RefreshCw } from '@lucide/vue'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Empty,
  EmptyDescription,
  EmptyHeader,
  EmptyTitle,
} from '@mts241alikhlash/ui/empty'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import { billsService } from '../../bills/services/billsService'
import { feeConfigsService } from '../../fee-configs/services/feeConfigsService'
import { referencesService } from '../../shared/services/referencesService'
import {
  buildFeeTypeBillingProgress,
  buildGradeBillingProgress,
} from '../utils/billingRecap'
import ArrearsFeeTypeProgressCard from './ArrearsFeeTypeProgressCard.vue'
import ArrearsGradeProgressCard from './ArrearsGradeProgressCard.vue'

const props = defineProps<{
  active: boolean
  fundId: string
  academicYearId: string
}>()

const { hasPermission } = useAuthSession()
const canReadBills = computed(() => hasPermission('finance-bills.read'))
const canReadFeeConfigs = computed(
  () =>
    hasPermission('finance-fee-configs.read') ||
    hasPermission('finance-fee-configs.manage'),
)

const queryParams = computed(() => ({
  ...(props.fundId !== 'ALL' && { fundId: props.fundId }),
  ...(props.academicYearId !== 'ALL' && {
    academicYearId: props.academicYearId,
  }),
}))

const billsQuery = useQuery({
  queryKey: ['finance', 'reports', 'billing-recap-bills', queryParams],
  queryFn: () => billsService.listAllForRecap(queryParams.value),
  enabled: computed(() => props.active && canReadBills.value),
})

const studentsQuery = useQuery({
  queryKey: ['finance', 'references', 'students', 'all'],
  queryFn: () => referencesService.searchStudents({ limit: 1000 }),
  enabled: computed(() => props.active && canReadBills.value),
})

const feeTypesQuery = useQuery({
  queryKey: ['finance', 'fee-configs', 'types'],
  queryFn: () => feeConfigsService.listFeeTypes(),
  enabled: computed(() => props.active && canReadFeeConfigs.value),
})

const studentGradeByUserId = computed(() => {
  const map = new Map<string, string>()
  for (const stu of studentsQuery.data.value ?? []) {
    if (stu.gradeName) map.set(stu.userId, stu.gradeName)
  }
  return map
})

const feeTypesById = computed(
  () =>
    new Map(
      (feeTypesQuery.data.value ?? []).map((ft) => [
        ft.id,
        { code: ft.code, name: ft.name },
      ]),
    ),
)

const bills = computed(() => billsQuery.data.value?.data ?? [])
const totalBillsCount = computed(() => billsQuery.data.value?.total ?? 0)
const isTruncated = computed(() => billsQuery.data.value?.truncated ?? false)

const gradeProgress = computed(() =>
  buildGradeBillingProgress(bills.value, studentGradeByUserId.value),
)

const feeTypeProgress = computed(() =>
  buildFeeTypeBillingProgress(bills.value, feeTypesById.value),
)

function exportGradeRecap() {
  downloadCsv(
    'rekap-progres-per-kelas.csv',
    [
      'Tingkat / Kelas',
      'Jumlah Santri',
      'Jumlah Tagihan',
      'Total Tagihan',
      'Terbayar',
      'Sisa',
      'Progres (%)',
    ],
    gradeProgress.value.rows.map((row) => [
      row.groupName,
      row.payerCount,
      row.billCount,
      row.billed,
      row.paid,
      row.remaining,
      row.progressPercent,
    ]),
  )
}

function exportFeeTypeRecap() {
  downloadCsv(
    'rekap-progres-per-jenis-biaya.csv',
    [
      'Jenis Biaya',
      'Jumlah Item',
      'Total Tagihan',
      'Terbayar',
      'Sisa',
      'Progres (%)',
    ],
    feeTypeProgress.value.rows.map((row) => [
      row.label,
      row.itemCount,
      row.billed,
      row.paid,
      row.remaining,
      row.progressPercent,
    ]),
  )
}
</script>

<template>
  <div
    class="space-y-4"
    data-testid="arrears-progress-tab"
  >
    <Alert
      v-if="!canReadBills"
      role="alert"
    >
      <AlertTitle>Izin tagihan diperlukan</AlertTitle>
      <AlertDescription>
        Rekap progres memerlukan izin finance-bills.read untuk menghitung total
        tagihan dan realisasi pembayaran.
      </AlertDescription>
    </Alert>

    <div
      v-else-if="billsQuery.isPending.value"
      class="space-y-3"
    >
      <Skeleton class="h-32 w-full" />
      <Skeleton class="h-32 w-full" />
    </div>

    <Alert
      v-else-if="billsQuery.isError.value"
      variant="destructive"
      role="alert"
    >
      <AlertTitle>Gagal memuat rekap progres tagihan</AlertTitle>
      <AlertDescription class="flex items-center justify-between gap-2">
        <span>Terjadi gangguan saat mengambil data tagihan.</span>
        <Button
          type="button"
          variant="outline"
          @click="() => void billsQuery.refetch()"
        >
          <RefreshCw aria-hidden="true" />
          Muat Ulang
        </Button>
      </AlertDescription>
    </Alert>

    <Empty
      v-else-if="bills.length === 0"
      class="border"
    >
      <EmptyHeader>
        <EmptyTitle>Belum ada data tagihan</EmptyTitle>
        <EmptyDescription>
          Tidak ada tagihan yang cocok dengan filter pos dana dan tahun ajaran
          saat ini.
        </EmptyDescription>
      </EmptyHeader>
    </Empty>

    <template v-else>
      <Alert
        v-if="isTruncated"
        data-testid="arrears-progress-truncated-alert"
      >
        <AlertTriangle aria-hidden="true" />
        <AlertTitle>Batas Pengambilan Data Tercapai</AlertTitle>
        <AlertDescription>
          Rekap progres menghitung
          {{ formatNumber(bills.length) }} dari total
          {{ formatNumber(totalBillsCount) }} tagihan (maksimal 1.000 tagihan
          pertama). Persempit filter pos dana atau tahun ajaran untuk melihat
          seluruh data.
        </AlertDescription>
      </Alert>

      <ArrearsGradeProgressCard
        :rows="gradeProgress.rows"
        :totals="gradeProgress.totals"
        @export="exportGradeRecap"
      />

      <ArrearsFeeTypeProgressCard
        :rows="feeTypeProgress.rows"
        :totals="feeTypeProgress.totals"
        @export="exportFeeTypeRecap"
      />
    </template>
  </div>
</template>
