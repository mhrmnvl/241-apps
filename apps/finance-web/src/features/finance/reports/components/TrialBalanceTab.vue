<script setup lang="ts">
import { useId } from 'vue'
import { RefreshCw, Scale } from '@lucide/vue'
import { DateRangePicker } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Button } from '@mts241alikhlash/ui/button'
import {
  Empty,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
} from '@mts241alikhlash/ui/empty'
import { FloatingLabelField } from '@mts241alikhlash/ui/form'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@mts241alikhlash/ui/select'
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import type {
  DateRangeValue,
  FundItem,
  TrialBalanceReport,
} from '../../shared/types'
import type { SemesterPresetOption } from '../composables/useSemesterPresets'
import SemesterPresetField from './SemesterPresetField.vue'
import TrialBalanceTable from './TrialBalanceTable.vue'

defineProps<{
  funds: FundItem[]
  semesterPresets?: SemesterPresetOption[]
  report: TrialBalanceReport | undefined
  isPending: boolean
  isError: boolean
  onRetry: () => void
}>()

const fundId = defineModel<string>('fundId', { required: true })
const dateRange = defineModel<DateRangeValue>('dateRange', { required: true })

const fundSelectId = useId()
const dateId = useId()
</script>

<template>
  <div class="space-y-4">
    <div class="no-print flex flex-wrap items-end gap-3">
      <FloatingLabelField
        label="Pos Dana"
        :for="fundSelectId"
        class="w-full sm:w-48"
        floating
      >
        <Select v-model="fundId">
          <SelectTrigger
            :id="fundSelectId"
            class="w-full"
          >
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value="ALL">Semua Pos</SelectItem>
            <SelectItem
              v-for="fund in funds"
              :key="fund.id"
              :value="fund.id"
            >
              {{ fund.name }}
            </SelectItem>
          </SelectContent>
        </Select>
      </FloatingLabelField>

      <FloatingLabelField
        label="Rentang Tanggal"
        :for="dateId"
        class="w-full sm:w-56"
        floating
      >
        <DateRangePicker
          :id="dateId"
          v-model="dateRange"
        />
      </FloatingLabelField>

      <SemesterPresetField
        v-if="semesterPresets?.length"
        v-model:date-range="dateRange"
        :presets="semesterPresets"
        inline
      />
    </div>

    <div
      v-if="isPending"
      class="space-y-3"
    >
      <Skeleton class="h-10 w-full" />
      <Skeleton class="h-48 w-full" />
    </div>

    <Alert
      v-else-if="isError"
      variant="destructive"
      role="alert"
    >
      <AlertTitle>Gagal memuat Neraca Saldo</AlertTitle>
      <AlertDescription
        class="flex flex-wrap items-center justify-between gap-2"
      >
        <span>Terjadi gangguan saat mengambil data neraca saldo.</span>
        <Button
          type="button"
          variant="outline"
          @click="onRetry"
        >
          <RefreshCw aria-hidden="true" />
          Muat Ulang
        </Button>
      </AlertDescription>
    </Alert>

    <Empty
      v-else-if="!report || report.rows.length === 0"
      class="border"
    >
      <EmptyHeader>
        <EmptyMedia variant="icon">
          <Scale aria-hidden="true" />
        </EmptyMedia>
        <EmptyTitle>Belum ada saldo akun</EmptyTitle>
        <EmptyDescription>
          Tidak ada saldo atau mutasi akun pada periode yang dipilih.
        </EmptyDescription>
      </EmptyHeader>
    </Empty>

    <TrialBalanceTable
      v-else
      :report="report"
    />
  </div>
</template>
