<script setup lang="ts">
import {
  currentMonthWib,
  currentYearWib,
} from '@mts241alikhlash/web-shared/utils/format'
import { PageCard, SelectFilter, ServiceUnavailable } from '@mts241alikhlash/ui'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref, watch } from 'vue'
import { CalendarDays } from '@lucide/vue'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import { isHttpStatus } from '@/shared/api/errorMessage'
import { MONTH_OPTIONS, yearOptions } from '@/shared/period'
import PayslipCard from '../components/PayslipCard.vue'
import { useMyPayslip } from '../composables/usePayslips'

const year = ref(currentYearWib())
const month = ref(currentMonthWib())
const hasManualFilter = ref(false)

const YEAR_OPTIONS = yearOptions(currentYearWib())

const periodFilter = computed(() =>
  hasManualFilter.value ? { year: year.value, month: month.value } : null,
)

const payslipQuery = useMyPayslip(periodFilter)

const selectedMonth = computed({
  get: () => String(month.value),
  set: (val: string) => {
    hasManualFilter.value = true
    month.value = Number(val)
  },
})

const selectedYear = computed({
  get: () => String(year.value),
  set: (val: string) => {
    hasManualFilter.value = true
    year.value = Number(val)
  },
})

watch(
  () => payslipQuery.data.value,
  (loaded) => {
    if (loaded && !hasManualFilter.value) {
      year.value = loaded.run.year
      month.value = loaded.run.month
    }
  },
)

const notYetPublished = computed(
  () =>
    payslipQuery.isError.value && isHttpStatus(payslipQuery.error.value, 404),
)

const loadError = computed(() =>
  payslipQuery.isError.value && !notYetPublished.value
    ? readServiceError(payslipQuery.error.value, 'Gagal memuat slip gaji.')
    : null,
)
</script>

<template>
  <PageCard title="Slip Gaji Saya">
    <div class="flex flex-wrap items-center gap-3">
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
    </div>
    <div
      v-if="payslipQuery.isPending.value"
      class="space-y-4 py-6"
    >
      <Skeleton class="h-8 w-64 rounded-md" />
      <div class="grid grid-cols-2 gap-3 sm:grid-cols-4">
        <Skeleton
          v-for="i in 4"
          :key="i"
          class="h-16 rounded-xl"
        />
      </div>
      <Skeleton class="h-48 w-full rounded-xl" />
    </div>
    <PayslipCard
      v-else-if="payslipQuery.data.value"
      :payslip="payslipQuery.data.value"
    />
    <div
      v-else-if="notYetPublished"
      class="rounded-xl border border-dashed p-12 text-center text-sm text-muted-foreground"
    >
      <CalendarDays class="mx-auto mb-2 h-8 w-8 text-muted-foreground/60" />
      <p class="font-medium text-foreground">Slip Gaji Belum Terbit</p>
      <p class="mt-1 text-xs text-muted-foreground">
        Slip gaji untuk periode ini belum disetujui atau terbit.
      </p>
    </div>
    <ServiceUnavailable
      v-else-if="loadError"
      subject="Slip gaji"
      :message="loadError"
      :retry="() => void payslipQuery.refetch()"
      :is-retrying="payslipQuery.isFetching.value"
    />
  </PageCard>
</template>
