<script setup lang="ts">
import { downloadCsv } from '@mts241alikhlash/web-shared/utils/download'
import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref, watch } from 'vue'
import { Download, Layers } from '@lucide/vue'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import {
  Empty,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
} from '@mts241alikhlash/ui/empty'
import type {
  AcademicYearRefItem,
  DashboardClassActivityRecap,
} from '../../shared/types'
import DashboardActivityRecapFilters from './DashboardActivityRecapFilters.vue'
import DashboardActivityRecapTable from './DashboardActivityRecapTable.vue'

const props = defineProps<{
  recaps: DashboardClassActivityRecap[]
  academicYears: AcademicYearRefItem[]
}>()

const academicYearId = defineModel<string>('academicYearId', {
  required: true,
})

const selectedClass = ref('ALL')
const selectedFeeType = ref('ALL')

const classOptions = computed(() => {
  const seen = new Set<string>()
  const labels: string[] = []
  for (const row of props.recaps) {
    if (!seen.has(row.classLabel)) {
      seen.add(row.classLabel)
      labels.push(row.classLabel)
    }
  }
  return labels
})

const activityOptions = computed(() => {
  const map = new Map<string, string>()
  for (const row of props.recaps) {
    if (!map.has(row.feeTypeId)) {
      map.set(row.feeTypeId, row.feeTypeName)
    }
  }
  return [...map.entries()]
    .map(([id, name]) => ({ id, name }))
    .sort((a, b) => a.name.localeCompare(b.name, 'id'))
})

watch(classOptions, (options) => {
  if (selectedClass.value !== 'ALL' && !options.includes(selectedClass.value)) {
    selectedClass.value = 'ALL'
  }
})

watch(activityOptions, (options) => {
  if (
    selectedFeeType.value !== 'ALL' &&
    !options.some((item) => item.id === selectedFeeType.value)
  ) {
    selectedFeeType.value = 'ALL'
  }
})

const filteredRows = computed(() =>
  props.recaps.filter((row) => {
    if (
      selectedClass.value !== 'ALL' &&
      row.classLabel !== selectedClass.value
    ) {
      return false
    }
    if (
      selectedFeeType.value !== 'ALL' &&
      row.feeTypeId !== selectedFeeType.value
    ) {
      return false
    }
    return true
  }),
)

const totals = computed(() => {
  let billed = 0
  let paid = 0
  let remaining = 0
  for (const row of filteredRows.value) {
    billed += row.billedAmount
    paid += row.paidAmount
    remaining += row.remainingAmount
  }
  const progressPercent =
    billed > 0 ? Math.round((paid / billed) * 10000) / 100 : 0
  return { billed, paid, remaining, progressPercent }
})

function handleExportExcel() {
  downloadCsv(
    `rekap-kegiatan-per-kelas-${todayWib()}.csv`,
    [
      'Kelas / Kelompok',
      'Kegiatan / Biaya',
      'Pos Dana',
      'Jumlah Santri',
      'Tanggungan (Rp)',
      'Terbayar (Rp)',
      'Kurang (Rp)',
      'Progres (%)',
    ],
    [
      ...filteredRows.value.map((row) => [
        row.classLabel,
        row.feeTypeName,
        row.fundCode,
        row.payerCount,
        row.billedAmount,
        row.paidAmount,
        row.remainingAmount,
        row.progressPercent,
      ]),
      [
        'TOTAL',
        '',
        '',
        '',
        totals.value.billed,
        totals.value.paid,
        totals.value.remaining,
        totals.value.progressPercent,
      ],
    ],
  )
}
</script>

<template>
  <Card
    gap="none"
    data-testid="dashboard-activity-recap-card"
  >
    <CardHeader standard>
      <CardTitle size="md">
        Rekapitulasi Kegiatan Pembayaran per Kelas
      </CardTitle>
      <Button
        type="button"
        variant="outline"
        size="sm"
        :disabled="filteredRows.length === 0"
        data-testid="activity-recap-export-button"
        @click="handleExportExcel"
      >
        <Download aria-hidden="true" />
        Unduh Excel
      </Button>
    </CardHeader>

    <CardContent variant="flush">
      <DashboardActivityRecapFilters
        v-model:academic-year-id="academicYearId"
        v-model:selected-fee-type="selectedFeeType"
        v-model:selected-class="selectedClass"
        :academic-years="academicYears"
        :activity-options="activityOptions"
        :class-options="classOptions"
      />

      <div
        v-if="filteredRows.length === 0"
        class="p-4"
      >
        <Empty class="border">
          <EmptyHeader>
            <EmptyMedia variant="icon">
              <Layers aria-hidden="true" />
            </EmptyMedia>
            <EmptyTitle>Belum ada rekapitulasi kegiatan</EmptyTitle>
            <EmptyDescription>
              Tagihan kegiatan pada tahun ajaran dan filter yang dipilih akan
              tampil per kelas di sini.
            </EmptyDescription>
          </EmptyHeader>
        </Empty>
      </div>

      <DashboardActivityRecapTable
        v-else
        :rows="filteredRows"
        :totals="totals"
      />
    </CardContent>
  </Card>
</template>
