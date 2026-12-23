<script setup lang="ts">
import {
  formatDate,
  formatRupiah,
} from '@mts241alikhlash/web-shared/utils/format'
import { useId } from 'vue'
import { DatePicker } from '@mts241alikhlash/ui'
import {
  Card,
  CardContent,
  CardHeader,
  CardTitle,
} from '@mts241alikhlash/ui/card'
import type { DashboardDailyReceipts } from '../../shared/types'

defineProps<{
  dailyReceipts: DashboardDailyReceipts
}>()

const date = defineModel<string>('date', { required: true })
const dateInputId = useId()
</script>

<template>
  <Card
    gap="none"
    data-testid="dashboard-daily-receipts-card"
  >
    <CardHeader standard>
      <div>
        <CardTitle size="md">Penerimaan Harian</CardTitle>
        <p class="text-xs text-muted-foreground tabular-nums">
          Rekap pemasukan per {{ formatDate(dailyReceipts.date) }}
        </p>
      </div>
      <div class="w-44 shrink-0">
        <label
          :for="dateInputId"
          class="sr-only"
        >
          Tanggal penerimaan harian
        </label>
        <DatePicker
          :id="dateInputId"
          v-model="date"
          data-testid="dashboard-daily-date-picker"
        />
      </div>
    </CardHeader>

    <CardContent variant="standard">
      <div class="grid gap-3 sm:grid-cols-2 lg:grid-cols-5">
        <div class="rounded-md border bg-muted/20 p-3">
          <p class="text-xs text-muted-foreground">SPP</p>
          <p class="mt-1 text-lg font-semibold text-foreground tabular-nums">
            {{ formatRupiah(dailyReceipts.spp) }}
          </p>
        </div>

        <div class="rounded-md border bg-muted/20 p-3">
          <p class="text-xs text-muted-foreground">PPDB</p>
          <p class="mt-1 text-lg font-semibold text-foreground tabular-nums">
            {{ formatRupiah(dailyReceipts.ppdb) }}
          </p>
        </div>

        <div class="rounded-md border bg-muted/20 p-3">
          <p class="text-xs text-muted-foreground">Tabungan Santri</p>
          <p class="mt-1 text-lg font-semibold text-foreground tabular-nums">
            {{ formatRupiah(dailyReceipts.savings) }}
          </p>
        </div>

        <div class="rounded-md border bg-muted/20 p-3">
          <p class="text-xs text-muted-foreground">Kegiatan &amp; Lainnya</p>
          <p class="mt-1 text-lg font-semibold text-foreground tabular-nums">
            {{ formatRupiah(dailyReceipts.other) }}
          </p>
        </div>

        <div class="rounded-md border border-primary/30 bg-primary/5 p-3">
          <p class="text-xs font-medium text-primary">
            Total Penerimaan Harian
          </p>
          <p class="mt-1 text-lg font-semibold text-primary tabular-nums">
            {{ formatRupiah(dailyReceipts.total) }}
          </p>
        </div>
      </div>
    </CardContent>
  </Card>
</template>
