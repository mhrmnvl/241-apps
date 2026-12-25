<script setup lang="ts">
import { currentYearWib } from '@mts241alikhlash/web-shared/utils/format'
import { MONTH_NAMES } from '@mts241alikhlash/web-shared/constants/labels'
import { computed, ref } from 'vue'
import { toast } from 'vue-sonner'
import { AlertTriangle } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { DataTable } from '@mts241alikhlash/ui'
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
import {
  extractIncompleteRecords,
  notifyEmployeeError,
  type IncompleteRecord,
} from '@/shared/api/errorMessage'
import { createAttendancePeriodColumns } from '../components/attendancePeriodColumns'
import {
  useAttendancePeriods,
  useWorkPatternMutations,
} from '../composables/useWorkPatterns'
import type { AttendancePeriodRow } from '../types'

const { can } = useRoleGuard()
const currentYear = currentYearWib()
const YEAR_OPTIONS = Array.from({ length: 5 }, (_, i) => currentYear - 2 + i)

const year = ref(currentYear)
const blockingRecords = ref<IncompleteRecord[]>([])
const periodsQuery = useAttendancePeriods(year)
const { closePeriodMutation } = useWorkPatternMutations()

const selectedYear = computed({
  get: () => String(year.value),
  set: (val: string) => {
    year.value = Number(val)
    blockingRecords.value = []
  },
})

const rows = computed<AttendancePeriodRow[]>(() =>
  MONTH_NAMES.map((label, index) => {
    const month = index + 1
    const period = (periodsQuery.data.value ?? []).find(
      (p) => p.month === month,
    )
    return {
      month,
      label,
      status: period?.status ?? 'OPEN',
    }
  }),
)

async function handleClosePeriod(month: number) {
  blockingRecords.value = []
  try {
    await closePeriodMutation.mutateAsync({ year: year.value, month })
    toast.success('Periode kehadiran berhasil ditutup.')
  } catch (error: unknown) {
    const incomplete = extractIncompleteRecords(error)
    if (incomplete && incomplete.length > 0) {
      blockingRecords.value = incomplete
      return
    }
    notifyEmployeeError(error, 'Gagal menutup periode kehadiran.')
  }
}

const tableColumns = computed(() =>
  createAttendancePeriodColumns(can('presence-periods.close'), (month) => {
    void handleClosePeriod(month)
  }),
)
</script>

<template>
  <div class="px-4 pb-4 pt-1 sm:px-6 sm:pb-6 sm:pt-2">
    <Card gap="none">
      <CardHeader standard>
        <CardTitle size="lg">Periode Kehadiran</CardTitle>
      </CardHeader>

      <CardContent
        variant="standard"
        class="space-y-6"
      >
        <div class="flex flex-wrap items-center gap-3">
          <Select v-model="selectedYear">
            <SelectTrigger class="w-[120px]">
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
          v-if="blockingRecords.length > 0"
          class="space-y-2 rounded-lg border border-warning/30 bg-warning/10 p-4 text-sm text-warning"
        >
          <div class="flex items-start gap-2 font-medium">
            <AlertTriangle class="mt-0.5 h-4 w-4 shrink-0" />
            <p>
              Periode belum bisa ditutup: catatan berikut belum punya jam
              pulang. Perbaiki dulu di Kehadiran Pegawai.
            </p>
          </div>
          <ul class="ml-6 list-disc space-y-0.5 text-xs">
            <li
              v-for="record in blockingRecords"
              :key="record.userId + record.date"
            >
              {{ record.displayName ?? record.userId }} – {{ record.date }}
            </li>
          </ul>
        </div>

        <DataTable
          :columns="tableColumns"
          :data="rows"
          :is-loading="periodsQuery.isPending.value"
          hide-pagination
          hide-per-page
          item-label="periode kehadiran"
        />
      </CardContent>
    </Card>
  </div>
</template>
