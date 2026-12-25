<script setup lang="ts">
import {
  currentMonthWib,
  currentYearWib,
} from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref } from 'vue'
import { CalendarDays, Download, Lock, Unlock } from '@lucide/vue'
import {
  DataTable,
  DataTableEmpty,
  PageCard,
  SelectFilter,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import { downloadCsv } from '@mts241alikhlash/web-shared/utils/download'
import { MONTH_OPTIONS, yearOptions } from '@/shared/period'
import { recapColumns } from '../components/recapColumns'
import { useMonthlyRecap } from '../composables/useEmployeeAttendance'

const currentYear = currentYearWib()
const YEAR_OPTIONS = yearOptions(currentYear)

const year = ref(currentYear)
const month = ref(currentMonthWib())

const recapQuery = useMonthlyRecap(year, month)
const recap = computed(() => recapQuery.data.value ?? null)

const selectedMonth = computed({
  get: () => String(month.value),
  set: (val: string) => {
    month.value = Number(val)
  },
})

const selectedYear = computed({
  get: () => String(year.value),
  set: (val: string) => {
    year.value = Number(val)
  },
})

const CSV_HEADERS = [
  'Nama',
  'Hadir',
  'Alpa',
  'Terlambat',
  'Menit Terlambat',
  'Pulang Cepat',
  'Izin',
  'Dinas Luar',
  'Persentase Kehadiran',
]

function handleExport() {
  downloadCsv(
    `rekap-kehadiran-${year.value}-${month.value}.csv`,
    CSV_HEADERS,
    (recap.value?.rows ?? []).map((row) => [
      row.displayName || '—',
      row.presentDays,
      row.absentDays,
      row.lateCount,
      row.lateMinutes,
      row.earlyLeaveCount,
      row.leaveDays,
      row.officialDutyDays,
      row.attendanceRate,
    ]),
  )
}
</script>

<template>
  <PageCard title="Rekap Kehadiran Bulanan">
    <template #actions>
      <Button
        variant="outline"
        :disabled="(recap?.rows.length ?? 0) === 0"
        @click="handleExport"
      >
        <Download class="h-4 w-4" /> Ekspor CSV
      </Button>
    </template>
    <div
      v-if="recap"
      class="flex flex-wrap items-center gap-2"
    >
      <div
        class="flex items-center gap-1.5 rounded-md border bg-muted/40 px-2.5 py-1 text-xs font-medium text-muted-foreground"
      >
        <CalendarDays class="h-3.5 w-3.5 text-foreground/70" />
        <span v-if="recap.period.workingDays == null">
          Hari kerja belum diketahui (kalender akademik tidak terbaca)
        </span>
        <span v-else>
          Total:
          <strong class="font-semibold text-foreground">
            {{ recap.period.workingDays }} Hari Kerja
          </strong>
        </span>
      </div>
      <Badge
        :variant="recap.period.status === 'CLOSED' ? 'warning' : 'success'"
      >
        <component
          :is="recap.period.status === 'CLOSED' ? Lock : Unlock"
          class="h-3.5 w-3.5 shrink-0"
        />
        <span>
          {{
            recap.period.status === 'CLOSED'
              ? 'Periode Ditutup'
              : 'Periode Terbuka'
          }}
        </span>
      </Badge>
    </div>
    <ServiceUnavailable
      v-if="recapQuery.isError.value"
      subject="Rekap kehadiran"
      message="Terjadi gangguan saat mengambil rekap kehadiran."
      :retry="() => void recapQuery.refetch()"
      :is-retrying="recapQuery.isFetching.value"
    />
    <DataTable
      v-else
      mobile="cards"
      :columns="recapColumns"
      :data="recap?.rows ?? []"
      :is-loading="recapQuery.isPending.value"
      item-label="rekap kehadiran pegawai"
    >
      <template #filters>
        <SelectFilter
          v-model="selectedMonth"
          label="Bulan"
          :options="MONTH_OPTIONS"
        />
        <SelectFilter
          v-model="selectedYear"
          label="Tahun"
          :options="YEAR_OPTIONS"
        />
      </template>
      <template #empty>
        <DataTableEmpty
          message="Belum ada rekap kehadiran untuk periode ini."
        />
      </template>
    </DataTable>
  </PageCard>
</template>
