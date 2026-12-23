<script setup lang="ts">
import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import { useId } from 'vue'
import { AlertTriangle, CheckCircle2, Landmark, RefreshCw } from '@lucide/vue'
import { DatePicker } from '@mts241alikhlash/ui'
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
import { Skeleton } from '@mts241alikhlash/ui/skeleton'
import type { BalanceSheetReport } from '../../shared/types'
import type { SemesterPresetOption } from '../composables/useSemesterPresets'
import BalanceSheetTable from './BalanceSheetTable.vue'
import SemesterPresetField from './SemesterPresetField.vue'

defineProps<{
  semesterPresets?: SemesterPresetOption[]
  report: BalanceSheetReport | undefined
  isPending: boolean
  isError: boolean
  onRetry: () => void
}>()

const asOfDate = defineModel<string>('asOfDate', { required: true })
const asOfId = useId()
</script>

<template>
  <div class="space-y-4">
    <div class="no-print flex flex-wrap items-end gap-3">
      <FloatingLabelField
        label="Per Tanggal"
        :for="asOfId"
        class="w-full sm:w-52"
        floating
      >
        <DatePicker
          :id="asOfId"
          v-model="asOfDate"
          allow-future-dates
        />
      </FloatingLabelField>

      <SemesterPresetField
        v-if="semesterPresets?.length"
        v-model:as-of-date="asOfDate"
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
      <AlertTitle>Gagal memuat Neraca</AlertTitle>
      <AlertDescription
        class="flex flex-wrap items-center justify-between gap-2"
      >
        <span>Terjadi gangguan saat mengambil laporan posisi keuangan.</span>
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
          <Landmark aria-hidden="true" />
        </EmptyMedia>
        <EmptyTitle>Data neraca belum tersedia</EmptyTitle>
        <EmptyDescription>
          Pilih tanggal posisi untuk menampilkan neraca ISAK 35.
        </EmptyDescription>
      </EmptyHeader>
    </Empty>

    <template v-else>
      <dl
        class="flex flex-wrap items-start justify-between gap-x-6 gap-y-2 rounded-md border bg-muted/30 px-4 py-2"
      >
        <div class="flex flex-col gap-0.5">
          <dt class="text-control text-muted-foreground">Total Aset</dt>
          <dd class="font-semibold tabular-nums">
            {{ formatRupiah(report.totals.assets.total) }}
          </dd>
        </div>
        <div class="flex flex-col gap-0.5">
          <dt class="text-control text-muted-foreground">Total Liabilitas</dt>
          <dd class="font-semibold tabular-nums">
            {{ formatRupiah(report.totals.liabilities.total) }}
          </dd>
        </div>
        <div class="flex flex-col gap-0.5">
          <dt class="text-control text-muted-foreground">Total Aset Neto</dt>
          <dd class="font-semibold tabular-nums">
            {{ formatRupiah(report.totals.netAssets.total) }}
          </dd>
        </div>
        <div class="flex flex-col gap-0.5">
          <dt class="text-control text-muted-foreground">Keseimbangan</dt>
          <dd>
            <Badge
              :variant="report.isBalanced ? 'success' : 'destructive'"
              data-testid="balance-sheet-status-badge"
            >
              <CheckCircle2
                v-if="report.isBalanced"
                aria-hidden="true"
              />
              <AlertTriangle
                v-else
                aria-hidden="true"
              />
              {{
                report.isBalanced ? 'Neraca Seimbang' : 'Neraca Tidak Seimbang'
              }}
            </Badge>
          </dd>
        </div>
      </dl>

      <BalanceSheetTable :report="report" />
    </template>
  </div>
</template>
