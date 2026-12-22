<script setup lang="ts">
import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import type { ArrearsReport } from '../../shared/types'

defineProps<{
  report: ArrearsReport
}>()
</script>

<template>
  <dl
    class="flex flex-wrap items-start justify-between gap-x-6 gap-y-2 rounded-md border bg-muted/30 px-4 py-2"
    data-testid="arrears-summary-strip"
  >
    <div class="flex flex-col gap-0.5">
      <dt class="text-control text-muted-foreground">Jumlah Pembayar</dt>
      <dd class="font-medium tabular-nums">
        {{ report.totals.payerCount }} pembayar ({{
          report.totals.openBillCount
        }}
        tagihan)
      </dd>
    </div>
    <div class="flex flex-col gap-0.5">
      <dt class="text-control text-muted-foreground">Cicilan Berjalan</dt>
      <dd class="font-semibold tabular-nums">
        {{ formatRupiah(report.totals.runningInstallmentRemaining) }}
      </dd>
    </div>
    <div class="flex flex-col gap-0.5">
      <dt class="text-control text-muted-foreground">Menunggak</dt>
      <dd
        class="font-semibold tabular-nums"
        :class="
          report.totals.overdueAmount > 0
            ? 'text-destructive'
            : 'text-foreground'
        "
      >
        {{ formatRupiah(report.totals.overdueAmount) }}
      </dd>
    </div>
    <div class="flex flex-col gap-0.5">
      <dt class="text-control text-muted-foreground">Total Piutang Terbuka</dt>
      <dd class="font-semibold tabular-nums">
        {{ formatRupiah(report.totals.totalRemaining) }}
      </dd>
    </div>
  </dl>
</template>
