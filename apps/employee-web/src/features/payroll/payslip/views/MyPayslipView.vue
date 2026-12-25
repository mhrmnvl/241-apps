<script setup lang="ts">
import {
  currentMonthWib,
  currentYearWib,
} from '@mts241alikhlash/web-shared/utils/format'
import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { MONTH_NAMES } from '@mts241alikhlash/web-shared/constants/labels'
import { computed, ref, watch } from 'vue'
import { CalendarDays } from '@lucide/vue'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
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
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import { isHttpStatus } from '@/shared/api/errorMessage'
import PayslipCard from '../components/PayslipCard.vue'
import { useMyPayslip } from '../composables/usePayslips'

const year = ref(currentYearWib())
const month = ref(currentMonthWib())
const hasManualFilter = ref(false)

const years = Array.from(
  { length: 5 },
  (_, index) => currentYearWib() - 2 + index,
)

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
  <div class="space-y-6 p-4 sm:p-6">
    <Card
      gap="none"
      class="overflow-hidden"
    >
      <CardHeader standard>
        <CardTitle size="lg">Slip Gaji Saya</CardTitle>
      </CardHeader>

      <CardContent
        variant="standard"
        class="space-y-6"
      >
        <div class="flex flex-wrap items-center gap-3">
          <Select v-model="selectedMonth">
            <SelectTrigger class="w-[140px]">
              <SelectValue placeholder="Bulan" />
            </SelectTrigger>
            <SelectContent>
              <SelectItem
                v-for="(name, index) in MONTH_NAMES"
                :key="name"
                :value="String(index + 1)"
              >
                {{ name }}
              </SelectItem>
            </SelectContent>
          </Select>

          <Select v-model="selectedYear">
            <SelectTrigger class="w-[100px]">
              <SelectValue placeholder="Tahun" />
            </SelectTrigger>
            <SelectContent>
              <SelectItem
                v-for="option in years"
                :key="option"
                :value="String(option)"
              >
                {{ option }}
              </SelectItem>
            </SelectContent>
          </Select>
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

        <Alert
          v-else-if="loadError"
          variant="destructive"
        >
          <AlertTitle>Gagal Memuat Slip Gaji</AlertTitle>
          <AlertDescription>{{ loadError }}</AlertDescription>
        </Alert>
      </CardContent>
    </Card>
  </div>
</template>
