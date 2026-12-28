<script setup lang="ts">
import { currentYearWib } from '@mts241alikhlash/web-shared/utils/format'
import { MONTH_NAMES } from '@mts241alikhlash/web-shared/constants/labels'
import { computed, ref } from 'vue'
import { toast } from 'vue-sonner'
import { AlertTriangle } from '@lucide/vue'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  DataTable,
  PageCard,
  SelectFilter,
  ServiceUnavailable,
} from '@mts241alikhlash/ui'
import {
  extractIncompleteRecords,
  notifyEmployeeError,
  type IncompleteRecord,
} from '@/shared/api/errorMessage'
import { yearOptions } from '@/shared/period'
import { createAttendancePeriodColumns } from '../components/attendancePeriodColumns'
import {
  useAttendancePeriods,
  useWorkPatternMutations,
} from '../composables/useWorkPatterns'
import type { AttendancePeriodRow } from '../types'

const { can } = useRoleGuard()
const currentYear = currentYearWib()
const YEAR_OPTIONS = yearOptions(currentYear)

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
  createAttendancePeriodColumns(
    can('presence-periods.close'),
    year.value,
    (month) => {
      void handleClosePeriod(month)
    },
  ),
)
</script>

<template>
  <PageCard title="Periode Kehadiran">
    <div
      v-if="blockingRecords.length > 0"
      class="space-y-2 rounded-lg border border-warning/30 bg-warning-soft p-4 text-sm text-warning"
    >
      <div class="flex items-start gap-2 font-medium">
        <AlertTriangle class="mt-0.5 h-4 w-4 shrink-0" />
        <p>
          Periode belum bisa ditutup: catatan berikut belum punya jam pulang.
          Perbaiki dulu di Kehadiran Pegawai.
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
    <ServiceUnavailable
      v-if="periodsQuery.isError.value"
      subject="Periode kehadiran"
      message="Terjadi gangguan saat mengambil periode kehadiran."
      :retry="() => void periodsQuery.refetch()"
      :is-retrying="periodsQuery.isFetching.value"
    />
    <DataTable
      v-else
      mobile="cards"
      :columns="tableColumns"
      :data="rows"
      :is-loading="periodsQuery.isPending.value"
      hide-pagination
      hide-per-page
      item-label="periode kehadiran"
    >
      <template #filters>
        <SelectFilter
          v-model="selectedYear"
          label="Tahun"
          :options="YEAR_OPTIONS"
        />
      </template>
    </DataTable>
  </PageCard>
</template>
