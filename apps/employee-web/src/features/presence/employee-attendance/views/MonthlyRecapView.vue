<script setup lang="ts">
import {
  currentMonthWib,
  currentYearWib,
} from '@mts241alikhlash/web-shared/utils/format'
import { MONTH_NAMES } from '@mts241alikhlash/web-shared/constants/labels'
import { computed, ref } from 'vue'
import { CalendarDays, Download, Lock, Unlock } from '@lucide/vue'
import { DataTable, DataTableEmpty } from '@mts241alikhlash/ui'
import { Badge } from '@mts241alikhlash/ui/badge'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { downloadCsv } from '@mts241alikhlash/web-shared/utils/download'
import { recapColumns } from '../components/recapColumns'
import { useMonthlyRecap } from '../composables/useEmployeeAttendance'

const currentYear = currentYearWib()
const YEAR_OPTIONS = Array.from({ length: 5 }, (_, i) => currentYear - 2 + i)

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
  <div class="px-4 pb-4 pt-1 sm:px-6 sm:pb-6 sm:pt-2">
    <Card gap="none">
      <CardHeader standard>
        <CardTitle size="lg">Rekap Kehadiran Bulanan</CardTitle>
        <Button
          variant="outline"
          :disabled="(recap?.rows.length ?? 0) === 0"
          @click="handleExport"
        >
          <Download class="h-4 w-4" />
          Ekspor CSV
        </Button>
      </CardHeader>

      <CardContent
        variant="standard"
        class="space-y-6"
      >
        <div class="flex flex-wrap items-center justify-between gap-3">
          <div class="flex flex-wrap items-center gap-3">
            <Select v-model="selectedMonth">
              <SelectTrigger class="w-[140px]">
                <SelectValue placeholder="Bulan" />
              </SelectTrigger>
              <SelectContent>
                <SelectItem
                  v-for="(label, idx) in MONTH_NAMES"
                  :key="label"
                  :value="String(idx + 1)"
                >
                  {{ label }}
                </SelectItem>
              </SelectContent>
            </Select>

            <Select v-model="selectedYear">
              <SelectTrigger class="w-[100px]">
                <SelectValue placeholder="Tahun" />
              </SelectTrigger>
              <SelectContent>
                <SelectItem
                  v-for="y in YEAR_OPTIONS"
                  :key="y"
                  :value="String(y)"
                >
                  {{ y }}
                </SelectItem>
              </SelectContent>
            </Select>
          </div>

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
              :variant="
                recap.period.status === 'CLOSED' ? 'warning' : 'success'
              "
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
        </div>

        <DataTable
          :columns="recapColumns"
          :data="recap?.rows ?? []"
          :is-loading="recapQuery.isPending.value"
          item-label="rekap kehadiran pegawai"
        >
          <template #empty>
            <DataTableEmpty
              message="Belum ada rekap kehadiran untuk periode ini."
            />
          </template>
        </DataTable>
      </CardContent>
    </Card>
  </div>
</template>
