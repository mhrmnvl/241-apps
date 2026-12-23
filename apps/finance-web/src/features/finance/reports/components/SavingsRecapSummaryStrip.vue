<script setup lang="ts">
import { formatRupiah } from '@mts241alikhlash/web-shared/utils/format'
import type { SavingsRecapReport } from '../../shared/types'

defineProps<{
  report: SavingsRecapReport
}>()
</script>

<template>
  <dl
    class="flex flex-wrap items-start justify-between gap-x-6 gap-y-2 rounded-md border bg-muted/30 px-4 py-2"
    data-testid="savings-recap-summary-strip"
  >
    <div class="flex flex-col gap-0.5">
      <dt class="text-control text-muted-foreground">Jumlah Rekening</dt>
      <dd class="font-medium tabular-nums">
        {{ report.totals.accountCount }} rekening
      </dd>
    </div>
    <div class="flex flex-col gap-0.5">
      <dt class="text-control text-muted-foreground">Total Setoran</dt>
      <dd class="font-semibold text-success tabular-nums">
        {{ formatRupiah(report.totals.totalDeposits) }}
      </dd>
    </div>
    <div class="flex flex-col gap-0.5">
      <dt class="text-control text-muted-foreground">Total Penarikan</dt>
      <dd class="font-semibold text-destructive tabular-nums">
        {{ formatRupiah(report.totals.totalWithdrawals) }}
      </dd>
    </div>
    <div class="flex flex-col gap-0.5">
      <dt class="text-control text-muted-foreground">
        Total Kewajiban Tabungan
      </dt>
      <dd class="font-semibold tabular-nums">
        {{ formatRupiah(report.totals.totalSavingsLiability) }}
      </dd>
    </div>
  </dl>
</template>
