<script setup lang="ts">
import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import { useId } from 'vue'
import {
  AlertTriangle,
  ArrowUpDown,
  CheckCircle2,
  RefreshCw,
} from '@lucide/vue'
import { DateRangePicker } from '@mts241alikhlash/ui'
import { Alert, AlertDescription, AlertTitle } from '@mts241alikhlash/ui/alert'
import { Badge } from '@mts241alikhlash/ui/badge'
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
  CashFlowReport,
  DateRangeValue,
  FundItem,
} from '../../shared/types'
import type { SemesterPresetOption } from '../composables/useSemesterPresets'
import CashFlowTable from './CashFlowTable.vue'
import SemesterPresetField from './SemesterPresetField.vue'

defineProps<{
  funds: FundItem[]
  semesterPresets?: SemesterPresetOption[]
  report: CashFlowReport | undefined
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
      <Skeleton class="h-14 w-full" />
      <Skeleton class="h-48 w-full" />
    </div>

    <Alert
      v-else-if="isError"
      variant="destructive"
      role="alert"
    >
      <AlertTitle>Gagal memuat Laporan Arus Kas</AlertTitle>
      <AlertDescription
        class="flex flex-wrap items-center justify-between gap-2"
      >
        <span>Terjadi gangguan saat mengambil laporan arus kas.</span>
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
      v-else-if="!report"
      class="border"
    >
      <EmptyHeader>
        <EmptyMedia variant="icon">
          <ArrowUpDown aria-hidden="true" />
        </EmptyMedia>
        <EmptyTitle>Data arus kas belum tersedia</EmptyTitle>
        <EmptyDescription>
          Pilih rentang tanggal untuk menampilkan laporan arus kas.
        </EmptyDescription>
      </EmptyHeader>
    </Empty>

    <template v-else>
      <dl
        class="flex flex-wrap items-start justify-between gap-x-6 gap-y-2 rounded-md border bg-muted/30 px-4 py-2"
      >
        <div class="flex flex-col gap-0.5">
          <dt class="text-control text-muted-foreground">Kas Awal Periode</dt>
          <dd class="font-semibold tabular-nums">
            {{ formatRupiah(report.openingCash) }}
          </dd>
        </div>
        <div class="flex flex-col gap-0.5">
          <dt class="text-control text-muted-foreground">Arus Kas Bersih</dt>
          <dd class="font-semibold tabular-nums">
            {{ formatRupiah(report.netCashChange) }}
          </dd>
        </div>
        <div class="flex flex-col gap-0.5">
          <dt class="text-control text-muted-foreground">Kas Akhir Periode</dt>
          <dd class="font-semibold tabular-nums">
            {{ formatRupiah(report.endingCash) }}
          </dd>
        </div>
        <div class="flex flex-col gap-0.5">
          <dt class="text-control text-muted-foreground">Rekonsiliasi</dt>
          <dd>
            <Badge :variant="report.isReconciled ? 'success' : 'destructive'">
              <CheckCircle2
                v-if="report.isReconciled"
                aria-hidden="true"
              />
              <AlertTriangle
                v-else
                aria-hidden="true"
              />
              {{ report.isReconciled ? 'Terekonsiliasi' : 'Selisih' }}
            </Badge>
          </dd>
        </div>
      </dl>

      <CashFlowTable :report="report" />
    </template>
  </div>
</template>
